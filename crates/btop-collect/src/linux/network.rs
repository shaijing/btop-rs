use std::collections::HashMap;
use std::sync::Mutex;

use btop_core::error::CollectorResult;
use btop_core::types::NetStats;

use crate::common::read_file_or_default;

#[derive(Debug, Clone, Default)]
pub struct NetState {
    prev_bytes: HashMap<String, (u64, u64)>,
}

impl NetState {
    pub fn new() -> Self {
        Self::default()
    }
}

pub fn collect(state: &Mutex<NetState>) -> CollectorResult<Vec<NetStats>> {
    let content = read_file_or_default("/proc/net/dev");
    let mut interfaces = Vec::new();
    let mut state = state.lock().unwrap();

    for line in content.lines() {
        if line.trim().starts_with("Inter") || line.trim().starts_with("face") {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 9 {
            continue;
        }
        let name = parts[0].trim_end_matches(':').to_string();
        if name == "lo" {
            continue;
        }

        let rx_bytes: u64 = parts[1].parse().unwrap_or(0);
        let tx_bytes: u64 = parts[9].parse().unwrap_or(0);

        let prev = state
            .prev_bytes
            .get(&name)
            .copied()
            .unwrap_or((rx_bytes, tx_bytes));
        let delta_rx = rx_bytes.saturating_sub(prev.0);
        let delta_tx = tx_bytes.saturating_sub(prev.1);

        state.prev_bytes.insert(name.clone(), (rx_bytes, tx_bytes));

        interfaces.push(NetStats {
            name,
            download: delta_rx,
            upload: delta_tx,
            total_download: rx_bytes,
            total_upload: tx_bytes,
            ip: None,
        });
    }

    Ok(interfaces)
}
