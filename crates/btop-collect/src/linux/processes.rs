use std::fs;

use btop_core::error::CollectorResult;
use btop_core::types::{Process, ProcessState};

use crate::common::read_file_or_default;

pub fn collect() -> CollectorResult<Vec<Process>> {
    let mut processes = Vec::new();

    let entries = match fs::read_dir("/proc") {
        Ok(e) => e,
        Err(_) => return Ok(processes),
    };

    for entry in entries.flatten() {
        let name = entry.file_name();
        let pid_str = match name.to_str() {
            Some(s) => s,
            None => continue,
        };
        let pid: u32 = match pid_str.parse() {
            Ok(v) => v,
            Err(_) => continue,
        };

        if let Some(proc_info) = read_process(pid) {
            processes.push(proc_info);
        }
    }

    Ok(processes)
}

fn read_process(pid: u32) -> Option<Process> {
    let stat_path = format!("/proc/{}/stat", pid);
    let stat_content = read_file_or_default(&stat_path);
    if stat_content.is_empty() {
        return None;
    }

    let (name, state_char, ppid, threads, rss_pages) = parse_stat(&stat_content)?;

    let status_content = read_file_or_default(&format!("/proc/{}/status", pid));
    let mem_bytes = if let Some(line) = status_content.lines().find(|l| l.starts_with("VmRSS:")) {
        line.split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u64>().ok())
            .map(|v| v * 1024)
            .unwrap_or(rss_pages * 4096)
    } else {
        rss_pages * 4096
    };

    let cmdline = read_file_or_default(&format!("/proc/{}/cmdline", pid))
        .replace('\0', " ")
        .trim()
        .to_string();

    let state = match state_char {
        'R' => ProcessState::Running,
        'S' => ProcessState::Sleeping,
        'D' => ProcessState::Idle,
        'Z' => ProcessState::Zombie,
        'T' | 't' => ProcessState::Stopped,
        _ => ProcessState::Unknown,
    };

    Some(Process {
        pid,
        ppid,
        name,
        cmdline,
        user: String::new(),
        cpu_percent: 0.0,
        mem_bytes,
        mem_percent: 0.0,
        threads,
        state,
        children: Vec::new(),
    })
}

fn parse_stat(content: &str) -> Option<(String, char, u32, u32, u64)> {
    // Find the last ')' to handle process names with spaces
    let end = content.rfind(')')?;
    let before = &content[..end];
    let after = &content[end + 1..];

    let start = before.find('(')?;
    let name = before[start + 1..].to_string();

    let fields: Vec<&str> = after.split_whitespace().collect();
    if fields.len() < 19 {
        return None;
    }

    let state_char = fields[0].chars().next()?;
    let ppid: u32 = fields[1].parse().ok()?;
    let threads: u32 = fields[16].parse().ok()?;
    let rss_pages: u64 = fields[19].parse().ok()?;

    Some((name, state_char, ppid, threads, rss_pages))
}
