use crate::metrics::{CpuStats, DiskStats, MemoryStats, NetworkStats};
use std::process::Command;

pub fn parse_key_value_mem(raw: &str) -> MemoryStats {
    let mut total_kb: u64 = 0;
    let mut free_kb: u64 = 0;
    for line in raw.lines() {
        if let Some((k, v)) = line.split_once('=') {
            let val = v.trim().parse::<u64>().unwrap_or(0);
            match k.trim() {
                "TotalVisibleMemorySize" => total_kb = val,
                "FreePhysicalMemory" => free_kb = val,
                _ => {}
            }
        }
    }
    let used_kb = total_kb.saturating_sub(free_kb);
    MemoryStats {
        total_mb: total_kb / 1024,
        used_mb: used_kb / 1024,
        free_mb: free_kb / 1024,
    }
}

pub fn parse_disk_csv(raw: &str) -> Vec<DiskStats> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let parts: Vec<&str> = line.trim().split(',').collect();
        if parts.len() == 3 {
            let mount = parts[0].trim().to_string();
            let total_b = parts[1].trim().parse::<u64>().unwrap_or(0);
            let free_b = parts[2].trim().parse::<u64>().unwrap_or(0);
            if total_b > 0 {
                let used_b = total_b.saturating_sub(free_b);
                out.push(DiskStats {
                    mount,
                    total_gb: total_b / (1024 * 1024 * 1024),
                    used_gb: used_b / (1024 * 1024 * 1024),
                });
            }
        }
    }
    out
}

fn run_ps(script: &str) -> Option<String> {
    Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
}

pub fn collect_memory() -> MemoryStats {
    let cmd = r#"$os = Get-CimInstance Win32_OperatingSystem; "TotalVisibleMemorySize=$($os.TotalVisibleMemorySize)"; "FreePhysicalMemory=$($os.FreePhysicalMemory)""#;
    run_ps(cmd)
        .map(|s| parse_key_value_mem(&s))
        .unwrap_or(MemoryStats {
            total_mb: 0,
            used_mb: 0,
            free_mb: 0,
        })
}

pub fn collect_cpu(cores: usize) -> CpuStats {
    let cmd = "(Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average";
    let usage = run_ps(cmd)
        .and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok())
        .unwrap_or(0.0)
        .clamp(0.0, 100.0);
    CpuStats {
        usage_percent: usage,
        logical_cores: cores,
        load_avg_1m: (usage / 100.0) * cores as f64,
    }
}

pub fn collect_uptime() -> u64 {
    let cmd = "[int]((Get-Date) - (Get-CimInstance Win32_OperatingSystem).LastBootUpTime).TotalSeconds";
    run_ps(cmd)
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

pub fn collect_disks() -> Vec<DiskStats> {
    let cmd = r#"Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' | ForEach-Object { "$($_.DeviceID),$($_.Size),$($_.FreeSpace)" }"#;
    run_ps(cmd).map(|s| parse_disk_csv(&s)).unwrap_or_default()
}

pub fn collect_network() -> Vec<NetworkStats> {
    let cmd = r#"Get-NetAdapterStatistics -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Name),$($_.ReceivedBytes),$($_.SentBytes)" }"#;
    run_ps(cmd)
        .map(|s| {
            s.lines()
                .filter_map(|line| {
                    let p: Vec<&str> = line.split(',').collect();
                    if p.len() == 3 {
                        Some(NetworkStats {
                            interface: p[0].trim().to_string(),
                            rx_bytes: p[1].trim().parse().unwrap_or(0),
                            tx_bytes: p[2].trim().parse().unwrap_or(0),
                        })
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}
