use std::fs;

use btop_core::types::SensorTemp;

pub fn collect_temps() -> Vec<SensorTemp> {
    let mut temps = Vec::new();

    let entries = match fs::read_dir("/sys/class/hwmon") {
        Ok(e) => e,
        Err(_) => return temps,
    };

    for entry in entries.flatten() {
        let hwmon_path = entry.path();
        let hwmon_name = match entry.file_name().into_string() {
            Ok(s) => s,
            Err(_) => continue,
        };

        let name_file = hwmon_path.join("name");
        let chip_name = fs::read_to_string(&name_file)
            .unwrap_or_default()
            .trim()
            .to_string();

        let sub_entries = match fs::read_dir(&hwmon_path) {
            Ok(e) => e,
            Err(_) => continue,
        };

        for sub in sub_entries.flatten() {
            let fname = match sub.file_name().into_string() {
                Ok(s) => s,
                Err(_) => continue,
            };
            if !fname.starts_with("temp") || !fname.ends_with("_input") {
                continue;
            }

            let label_file = hwmon_path.join(fname.replace("_input", "_label"));
            let label = fs::read_to_string(&label_file)
                .unwrap_or_default()
                .trim()
                .to_string();

            let sensor_name = if label.is_empty() {
                format!("{} {}", chip_name, fname)
            } else {
                format!("{} {}", chip_name, label)
            };

            let raw = fs::read_to_string(sub.path()).unwrap_or_default();
            let raw_trimmed = raw.trim();
            let milli: i64 = raw_trimmed.parse().unwrap_or(0);
            let temperature = milli as f32 / 1000.0;

            temps.push(SensorTemp {
                name: sensor_name,
                path: sub.path().to_string_lossy().to_string(),
                temperature,
            });
        }
    }

    temps
}
