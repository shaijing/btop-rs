use std::fs;

/// Read a file and return its contents, or an empty string if the file doesn't exist.
pub fn read_file_or_default(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// Parse the first whitespace-separated token from a line as a number.
pub fn parse_first_token<T: std::str::FromStr>(line: &str) -> Option<T> {
    line.split_whitespace().nth(1)?.parse().ok()
}

/// Parse a value from a /proc or /sys file line that looks like "Key:   1234 kB"
pub fn parse_kb_value(line: &str) -> Option<u64> {
    line.split_whitespace()
        .nth(1)?
        .parse::<u64>()
        .ok()
        .map(|v| v * 1024)
}

/// Parse a value from a /proc or /sys file line that looks like "Key:   1234"
pub fn parse_raw_value<T: std::str::FromStr>(line: &str) -> Option<T> {
    line.split_whitespace().nth(1)?.parse().ok()
}
