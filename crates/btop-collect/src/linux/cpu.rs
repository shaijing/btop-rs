use std::collections::HashMap;
use std::sync::Mutex;

use btop_core::error::CollectorResult;
use btop_core::types::{CpuCoreStats, CpuField, CpuStats};

use crate::common::read_file_or_default;

#[derive(Debug, Clone, Default)]
pub struct CpuState {
    prev_ticks: HashMap<String, Vec<u64>>,
}

impl CpuState {
    pub fn new() -> Self {
        Self::default()
    }
}

pub fn collect(state: &Mutex<CpuState>) -> CollectorResult<CpuStats> {
    let content = read_file_or_default("/proc/stat");
    let mut cpu = CpuStats::default();
    let mut cores: Vec<CpuCoreStats> = Vec::new();

    let mut state = state.lock().unwrap();

    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 8 {
            continue;
        }
        let key = parts[0];
        if !key.starts_with("cpu") {
            continue;
        }

        let ticks: Vec<u64> = parts[1..].iter().filter_map(|s| s.parse().ok()).collect();
        if ticks.len() < 8 {
            continue;
        }

        let total: u64 = ticks.iter().sum();
        let prev_total: u64 = state
            .prev_ticks
            .get(key)
            .map(|v| v.iter().sum())
            .unwrap_or(total);
        let delta_total = total.saturating_sub(prev_total);

        let calc_pct = |idx: usize| -> f64 {
            if delta_total == 0 {
                return 0.0;
            }
            let prev = state
                .prev_ticks
                .get(key)
                .and_then(|v| v.get(idx))
                .copied()
                .unwrap_or(0);
            let delta = ticks[idx].saturating_sub(prev);
            (delta as f64 / delta_total as f64) * 100.0
        };

        if key == "cpu" {
            cpu.user = calc_pct(0);
            cpu.nice = calc_pct(1);
            cpu.system = calc_pct(2);
            cpu.idle = calc_pct(3);
            cpu.iowait = calc_pct(4);
            cpu.irq = calc_pct(5);
            cpu.softirq = calc_pct(6);
            cpu.steal = calc_pct(7);
            cpu.total_percent = 100.0 - cpu.idle;
        } else if key.starts_with("cpu") && key.len() > 3 {
            if let Ok(id) = key[3..].parse::<usize>() {
                cores.push(CpuCoreStats {
                    id,
                    user: calc_pct(0),
                    nice: calc_pct(1),
                    system: calc_pct(2),
                    idle: calc_pct(3),
                    iowait: calc_pct(4),
                    irq: calc_pct(5),
                    softirq: calc_pct(6),
                    steal: calc_pct(7),
                    temp: 0.0,
                });
            }
        }

        state.prev_ticks.insert(key.to_string(), ticks);
    }

    // Try to read frequencies from /proc/cpuinfo
    let cpuinfo = read_file_or_default("/proc/cpuinfo");
    let mut freqs: Vec<u64> = Vec::new();
    for line in cpuinfo.lines() {
        if line.starts_with("cpu MHz") || line.starts_with("cpu MHz") {
            if let Some(val) = line.split(':').nth(1) {
                if let Ok(mhz) = val.trim().parse::<f64>() {
                    freqs.push(mhz as u64);
                }
            }
        }
    }
    if !freqs.is_empty() {
        cpu.freq = freqs[0];
        let min = freqs.iter().copied().min().unwrap_or(0);
        let max = freqs.iter().copied().max().unwrap_or(0);
        cpu.freq_range = (min, max);
    }

    cpu.cores = cores;
    cpu.upper_graph_field = CpuField::Total;
    cpu.lower_graph_field = CpuField::User;
    Ok(cpu)
}
