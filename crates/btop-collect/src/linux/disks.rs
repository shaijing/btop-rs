use std::collections::HashMap;
use std::sync::Mutex;

use btop_core::error::CollectorResult;
use btop_core::types::DiskStats;

use crate::common::read_file_or_default;

#[derive(Debug, Clone, Default)]
pub struct DiskState {
    prev_io: HashMap<String, (u64, u64)>,
}

impl DiskState {
    pub fn new() -> Self {
        Self::default()
    }
}

pub fn collect(state: &Mutex<DiskState>) -> CollectorResult<Vec<DiskStats>> {
    let content = read_file_or_default("/proc/diskstats");
    let mut disks = Vec::new();
    let mut state = state.lock().unwrap();

    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 14 {
            continue;
        }
        let name = parts[2].to_string();

        // sectors read/written (field 6 and 10), 1 sector = 512 bytes
        let read_sectors: u64 = parts[5].parse().unwrap_or(0);
        let write_sectors: u64 = parts[9].parse().unwrap_or(0);
        let io_read = read_sectors * 512;
        let io_write = write_sectors * 512;

        let prev = state
            .prev_io
            .get(&name)
            .copied()
            .unwrap_or((io_read, io_write));
        let delta_read = io_read.saturating_sub(prev.0);
        let delta_write = io_write.saturating_sub(prev.1);
        let io_activity = (delta_read + delta_write) as f64;

        state.prev_io.insert(name.clone(), (io_read, io_write));

        // Heuristic: physical disks don't have digits in their name, partitions do
        let is_physical = !name.chars().any(|c| c.is_ascii_digit());

        disks.push(DiskStats {
            name,
            mountpoint: String::new(),
            fstype: String::new(),
            total: 0,
            used: 0,
            free: 0,
            used_percent: 0.0,
            io_read,
            io_write,
            io_activity,
            is_physical,
        });
    }

    Ok(disks)
}
