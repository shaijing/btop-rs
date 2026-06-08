/// Formats a floating-point value as a human-readable size string.
///
/// When `base_10` is `true`, uses SI units (1000) and suffixes B, KB, MB, GB, TB.
/// When `false`, uses binary units (1024) and suffixes B, KiB, MiB, GiB, TiB.
pub fn floating_humanizer(value: f64, base_10: bool) -> String {
    if value < 0.0 {
        return format!("-{}", floating_humanizer(-value, base_10));
    }

    let (base, suffixes): (f64, &[&str]) = if base_10 {
        (1000.0, &["B", "KB", "MB", "GB", "TB", "PB"])
    } else {
        (1024.0, &["B", "KiB", "MiB", "GiB", "TiB", "PiB"])
    };

    if value < 1.0 {
        return format!("{:.2} {}", value, suffixes[0]);
    }

    let mut magnitude = value;
    let mut idx = 0;
    while magnitude >= base && idx + 1 < suffixes.len() {
        magnitude /= base;
        idx += 1;
    }

    if idx == 0 {
        format!("{:.0} {}", magnitude, suffixes[idx])
    } else if magnitude >= 100.0 {
        format!("{:.1} {}", magnitude, suffixes[idx])
    } else {
        format!("{:.2} {}", magnitude, suffixes[idx])
    }
}

/// Converts a duration in seconds to a human-readable uptime string.
///
/// Format: "Xd Xh Xm Xs" omitting zero components, or "0s" if input is 0.
pub fn seconds_to_uptime(secs: u64) -> String {
    if secs == 0 {
        return "0s".to_string();
    }

    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;

    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{}d", days));
    }
    if hours > 0 {
        parts.push(format!("{}h", hours));
    }
    if minutes > 0 {
        parts.push(format!("{}m", minutes));
    }
    if seconds > 0 || parts.is_empty() {
        parts.push(format!("{}s", seconds));
    }

    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_floating_humanizer_binary() {
        assert_eq!(floating_humanizer(0.0, false), "0.00 B");
        assert_eq!(floating_humanizer(512.0, false), "512 B");
        assert_eq!(floating_humanizer(1024.0, false), "1.00 KiB");
        assert_eq!(floating_humanizer(1536.0, false), "1.50 KiB");
        assert_eq!(floating_humanizer(1024.0 * 1024.0, false), "1.00 MiB");
        assert_eq!(floating_humanizer(-1024.0, false), "-1.00 KiB");
    }

    #[test]
    fn test_floating_humanizer_si() {
        assert_eq!(floating_humanizer(1000.0, true), "1.00 KB");
        assert_eq!(floating_humanizer(1500.0, true), "1.50 KB");
        assert_eq!(floating_humanizer(1_000_000.0, true), "1.00 MB");
    }

    #[test]
    fn test_seconds_to_uptime() {
        assert_eq!(seconds_to_uptime(0), "0s");
        assert_eq!(seconds_to_uptime(45), "45s");
        assert_eq!(seconds_to_uptime(125), "2m 5s");
        assert_eq!(seconds_to_uptime(3665), "1h 1m 5s");
        assert_eq!(seconds_to_uptime(90061), "1d 1h 1m 1s");
    }
}
