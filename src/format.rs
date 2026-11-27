use crate::metrics::HostSnapshot;
use crate::watchdog::Alert;

pub fn render_table(s: &HostSnapshot, alerts: &[Alert]) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "=== syspulse-rs | {} ({}/{}) | uptime {}s ===
",
        s.hostname, s.os, s.arch, s.uptime_secs
    ));
    out.push_str(&format!(
        "CPU    : {:5.1}% ({} cores, load1m {:.2})
",
        s.cpu.usage_percent, s.cpu.logical_cores, s.cpu.load_avg_1m
    ));
    out.push_str(&format!(
        "Memory : {:5.1}% ({} / {} MB)
",
        s.memory.usage_percent(),
        s.memory.used_mb,
        s.memory.total_mb
    ));
    for d in &s.disks {
        out.push_str(&format!(
            "Disk   : {:6} {:5.1}% ({} / {} GB)
",
            d.mount,
            d.usage_percent(),
            d.used_gb,
            d.total_gb
        ));
    }
    for n in &s.network {
        out.push_str(&format!(
            "Net    : {:12} rx={}B tx={}B
",
            n.interface, n.rx_bytes, n.tx_bytes
        ));
    }
    if alerts.is_empty() {
        out.push_str("Status : OK (no thresholds breached)
");
    } else {
        out.push_str("Alerts :
");
        for a in alerts {
            out.push_str(&format!("  - [{:?}] {}
", a.severity, a.message));
        }
    }
    out
}
