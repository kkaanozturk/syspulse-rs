use crate::metrics::{CpuStats, DiskStats, MemoryStats, NetworkStats};
use std::fs;
use std::process::Command;

pub fn parse_meminfo(raw: &str) -> MemoryStats {
    let mut total_kb: u64 = 0;
    let mut avail_kb: u64 = 0;
    let mut free_kb: u64 = 0;

    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        if let (Some(key), Some(val)) = (parts.next(), parts.next()) {
            let parsed = val.parse::<u64>().unwrap_or(0);
            match key {
                "MemTotal:" => total_kb = parsed,
                "MemAvailable:" => avail_kb = parsed,
                "MemFree:" => free_kb = parsed,
                _ => {}
            }
        }
    }

    let effective_free = if avail_kb > 0 { avail_kb } else { free_kb };
    let used_kb = total_kb.saturating_sub(effective_free);
    MemoryStats {
        total_mb: total_kb / 1024,
        used_mb: used_kb / 1024,
        free_mb: effective_free / 1024,
    }
}

pub fn parse_loadavg(raw: &str) -> f64 {
    raw.split_whitespace()
        .next()
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0)
}

pub fn parse_uptime(raw: &str) -> u64 {
    raw.split_whitespace()
        .next()
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| v as u64)
        .unwrap_or(0)
}

pub fn parse_net_dev(raw: &str) -> Vec<NetworkStats> {
    let mut out = Vec::new();
    for line in raw.lines().skip(2) {
        if let Some((iface, rest)) = line.split_once(':') {
            let iface = iface.trim();
            if iface == "lo" || iface.is_empty() {
                continue;
            }
            let cols: Vec<&str> = rest.split_whitespace().collect();
            if cols.len() >= 9 {
                let rx = cols[0].parse::<u64>().unwrap_or(0);
                let tx = cols[8].parse::<u64>().unwrap_or(0);
                out.push(NetworkStats {
                    interface: iface.to_string(),
                    rx_bytes: rx,
                    tx_bytes: tx,
                });
            }
        }
    }
    out
}

pub fn parse_df_output(raw: &str) -> Vec<DiskStats> {
    let mut disks = Vec::new();
    for line in raw.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 6 {
            let total_kb = cols[1].parse::<u64>().unwrap_or(0);
            let used_kb = cols[2].parse::<u64>().unwrap_or(0);
            let mount = cols[5].to_string();
            if total_kb > 0 {
                disks.push(DiskStats {
                    mount,
                    total_gb: total_kb / (1024 * 1024),
                    used_gb: used_kb / (1024 * 1024),
                });
            }
        }
    }
    disks
}

pub fn collect_memory() -> MemoryStats {
    fs::read_to_string("/proc/meminfo")
        .map(|s| parse_meminfo(&s))
        .unwrap_or(MemoryStats {
            total_mb: 0,
            used_mb: 0,
            free_mb: 0,
        })
}

pub fn collect_cpu(cores: usize) -> CpuStats {
    let load_1m = fs::read_to_string("/proc/loadavg")
        .map(|s| parse_loadavg(&s))
        .unwrap_or(0.0);
    let est_usage = if cores > 0 {
        ((load_1m / cores as f64) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    CpuStats {
        usage_percent: est_usage,
        logical_cores: cores,
        load_avg_1m: load_1m,
    }
}

pub fn collect_uptime() -> u64 {
    fs::read_to_string("/proc/uptime")
        .map(|s| parse_uptime(&s))
        .unwrap_or(0)
}

pub fn collect_disks() -> Vec<DiskStats> {
    Command::new("df")
        .args(["-P", "-k", "-x", "tmpfs", "-x", "devtmpfs"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| parse_df_output(&s))
        .unwrap_or_default()
}

pub fn collect_network() -> Vec<NetworkStats> {
    fs::read_to_string("/proc/net/dev")
        .map(|s| parse_net_dev(&s))
        .unwrap_or_default()
}
