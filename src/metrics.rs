use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq)]
pub struct CpuStats {
    pub usage_percent: f64,
    pub logical_cores: usize,
    pub load_avg_1m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MemoryStats {
    pub total_mb: u64,
    pub used_mb: u64,
    pub free_mb: u64,
}

impl MemoryStats {
    pub fn usage_percent(&self) -> f64 {
        if self.total_mb == 0 {
            return 0.0;
        }
        (self.used_mb as f64 / self.total_mb as f64) * 100.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DiskStats {
    pub mount: String,
    pub total_gb: u64,
    pub used_gb: u64,
}

impl DiskStats {
    pub fn usage_percent(&self) -> f64 {
        if self.total_gb == 0 {
            return 0.0;
        }
        (self.used_gb as f64 / self.total_gb as f64) * 100.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NetworkStats {
    pub interface: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct HostSnapshot {
    pub hostname: String,
    pub os: String,
    pub arch: String,
    pub uptime_secs: u64,
    pub timestamp_unix: u64,
    pub cpu: CpuStats,
    pub memory: MemoryStats,
    pub disks: Vec<DiskStats>,
    pub network: Vec<NetworkStats>,
}

impl HostSnapshot {
    pub fn total_rx_bytes(&self) -> u64 {
        self.network.iter().map(|n| n.rx_bytes).sum()
    }

    pub fn total_tx_bytes(&self) -> u64 {
        self.network.iter().map(|n| n.tx_bytes).sum()
    }
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
