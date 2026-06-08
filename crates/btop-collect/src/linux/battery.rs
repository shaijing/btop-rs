use std::fs;

use btop_core::types::{BatteryStats, BatteryStatus};

pub fn has_battery() -> bool {
    fs::read_dir("/sys/class/power_supply")
        .map(|mut d| d.next().is_some())
        .unwrap_or(false)
}

pub fn collect_all() -> Vec<BatteryStats> {
    let mut batteries = Vec::new();

    let entries = match fs::read_dir("/sys/class/power_supply") {
        Ok(e) => e,
        Err(_) => return batteries,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let name = match entry.file_name().into_string() {
            Ok(s) => s,
            Err(_) => continue,
        };

        // Only consider batteries, skip AC adapters
        let type_file = path.join("type");
        let ptype = fs::read_to_string(&type_file).unwrap_or_default();
        if !ptype.trim().eq_ignore_ascii_case("Battery") {
            continue;
        }

        let capacity = read_file_u64(&path.join("capacity")).unwrap_or(0) as f64;
        let status = read_status(&path.join("status"));

        let energy_now = read_file_u64(&path.join("energy_now"));
        let power_now = read_file_u64(&path.join("power_now"));
        let time_remaining = match (energy_now, power_now) {
            (Some(energy), Some(power)) if power > 0 => {
                let seconds = (energy * 3600) / power;
                Some(seconds)
            }
            _ => None,
        };

        let voltage_now = read_file_u64(&path.join("voltage_now"));
        let current_now = read_file_u64(&path.join("current_now"));
        let watts = match (voltage_now, current_now) {
            (Some(voltage), Some(current)) => {
                (voltage as f64 / 1_000_000.0) * (current as f64 / 1_000_000.0)
            }
            _ => 0.0,
        };

        let design_capacity = read_file_u64(&path.join("charge_full_design"))
            .or_else(|| read_file_u64(&path.join("energy_full_design")))
            .unwrap_or(0);

        batteries.push(BatteryStats {
            name,
            status,
            percent: capacity,
            time_remaining,
            watts,
            capacity: design_capacity,
        });
    }

    batteries
}

fn read_status(path: &std::path::Path) -> BatteryStatus {
    let raw = fs::read_to_string(path).unwrap_or_default();
    match raw.trim() {
        "Charging" => BatteryStatus::Charging,
        "Discharging" => BatteryStatus::Discharging,
        "Full" => BatteryStatus::Full,
        _ => BatteryStatus::Unknown,
    }
}

fn read_file_u64(path: &std::path::Path) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}
