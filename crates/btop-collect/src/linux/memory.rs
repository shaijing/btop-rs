use btop_core::error::CollectorResult;
use btop_core::types::MemStats;

use crate::common::read_file_or_default;

pub fn collect() -> CollectorResult<MemStats> {
    let content = read_file_or_default("/proc/meminfo");
    let mut mem = MemStats::default();

    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        let key = parts[0].trim_end_matches(':');
        let value: u64 = parts[1].parse().unwrap_or(0) * 1024;

        match key {
            "MemTotal" => mem.total = value,
            "MemFree" => mem.free = value,
            "MemAvailable" => mem.available = value,
            "Cached" => mem.cached = value,
            "SwapTotal" => mem.swap_total = value,
            "SwapFree" => mem.swap_free = value,
            _ => {}
        }
    }

    mem.used = mem.total.saturating_sub(mem.available);
    mem.swap_used = mem.swap_total.saturating_sub(mem.swap_free);

    Ok(mem)
}
