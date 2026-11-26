pub mod linux;
pub mod windows;

use crate::metrics::{now_unix, HostSnapshot};
use std::env;
use std::thread;

pub fn detect_hostname() -> String {
    env::var("COMPUTERNAME")
        .or_else(|_| env::var("HOSTNAME"))
        .or_else(|_| std::fs::read_to_string("/etc/hostname").map(|s| s.trim().to_string()))
        .unwrap_or_else(|_| "unknown-host".to_string())
}

pub fn logical_cores() -> usize {
    thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

pub fn collect_snapshot() -> HostSnapshot {
    let cores = logical_cores();
    let (cpu, memory, disks, network, uptime_secs) = if cfg!(target_os = "windows") {
        (
            windows::collect_cpu(cores),
            windows::collect_memory(),
            windows::collect_disks(),
            windows::collect_network(),
            windows::collect_uptime(),
        )
    } else {
        (
            linux::collect_cpu(cores),
            linux::collect_memory(),
            linux::collect_disks(),
            linux::collect_network(),
            linux::collect_uptime(),
        )
    };

    HostSnapshot {
        hostname: detect_hostname(),
        os: env::consts::OS.to_string(),
        arch: env::consts::ARCH.to_string(),
        uptime_secs,
        timestamp_unix: now_unix(),
        cpu,
        memory,
        disks,
        network,
    }
}
