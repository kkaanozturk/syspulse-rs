use crate::metrics::HostSnapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Ok,
    Warning,
    Critical,
}

#[derive(Debug, Clone)]
pub struct ThresholdConfig {
    pub cpu_warn: f64,
    pub cpu_crit: f64,
    pub mem_warn: f64,
    pub mem_crit: f64,
    pub disk_warn: f64,
    pub disk_crit: f64,
}

impl Default for ThresholdConfig {
    fn default() -> Self {
        Self {
            cpu_warn: 75.0,
            cpu_crit: 90.0,
            mem_warn: 80.0,
            mem_crit: 92.0,
            disk_warn: 80.0,
            disk_crit: 95.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    pub target: String,
    pub severity: Severity,
    pub message: String,
    pub value: f64,
}

pub fn evaluate(snapshot: &HostSnapshot, cfg: &ThresholdConfig) -> Vec<Alert> {
    let mut alerts = Vec::new();

    if snapshot.cpu.usage_percent >= cfg.cpu_crit {
        alerts.push(Alert {
            target: "cpu".into(),
            severity: Severity::Critical,
            message: format!("CPU usage critical: {:.1}%", snapshot.cpu.usage_percent),
            value: snapshot.cpu.usage_percent,
        });
    } else if snapshot.cpu.usage_percent >= cfg.cpu_warn {
        alerts.push(Alert {
            target: "cpu".into(),
            severity: Severity::Warning,
            message: format!("CPU usage elevated: {:.1}%", snapshot.cpu.usage_percent),
            value: snapshot.cpu.usage_percent,
        });
    }

    let mem_pct = snapshot.memory.usage_percent();
    if mem_pct >= cfg.mem_crit {
        alerts.push(Alert {
            target: "memory".into(),
            severity: Severity::Critical,
            message: format!("Memory usage critical: {:.1}%", mem_pct),
            value: mem_pct,
        });
    } else if mem_pct >= cfg.mem_warn {
        alerts.push(Alert {
            target: "memory".into(),
            severity: Severity::Warning,
            message: format!("Memory usage elevated: {:.1}%", mem_pct),
            value: mem_pct,
        });
    }

    for disk in &snapshot.disks {
        let pct = disk.usage_percent();
        if pct >= cfg.disk_crit {
            alerts.push(Alert {
                target: format!("disk:{}", disk.mount),
                severity: Severity::Critical,
                message: format!("Disk {} critical: {:.1}%", disk.mount, pct),
                value: pct,
            });
        } else if pct >= cfg.disk_warn {
            alerts.push(Alert {
                target: format!("disk:{}", disk.mount),
                severity: Severity::Warning,
                message: format!("Disk {} elevated: {:.1}%", disk.mount, pct),
                value: pct,
            });
        }
    }

    alerts
}
