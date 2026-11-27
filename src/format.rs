use crate::metrics::HostSnapshot;
use crate::watchdog::Alert;

fn esc_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn esc_prom(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " ")
}

pub fn render_table(s: &HostSnapshot, alerts: &[Alert]) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "=== syspulse-rs | {} ({}/{}) | uptime {}s ===\n",
        s.hostname, s.os, s.arch, s.uptime_secs
    ));
    out.push_str(&format!(
        "CPU    : {:5.1}% ({} cores, load1m {:.2})\n",
        s.cpu.usage_percent, s.cpu.logical_cores, s.cpu.load_avg_1m
    ));
    out.push_str(&format!(
        "Memory : {:5.1}% ({} / {} MB)\n",
        s.memory.usage_percent(),
        s.memory.used_mb,
        s.memory.total_mb
    ));
    for d in &s.disks {
        out.push_str(&format!(
            "Disk   : {:6} {:5.1}% ({} / {} GB)\n",
            d.mount,
            d.usage_percent(),
            d.used_gb,
            d.total_gb
        ));
    }
    for n in &s.network {
        out.push_str(&format!(
            "Net    : {:12} rx={}B tx={}B\n",
            n.interface, n.rx_bytes, n.tx_bytes
        ));
    }
    if alerts.is_empty() {
        out.push_str("Status : OK (no thresholds breached)\n");
    } else {
        out.push_str("Alerts :\n");
        for a in alerts {
            out.push_str(&format!("  - [{:?}] {}\n", a.severity, a.message));
        }
    }
    out
}

pub fn render_json(s: &HostSnapshot, alerts: &[Alert]) -> String {
    let disks: Vec<String> = s
        .disks
        .iter()
        .map(|d| {
            format!(
                "{{\"mount\":\"{}\",\"total_gb\":{},\"used_gb\":{},\"usage_percent\":{:.2}}}",
                esc_json(&d.mount),
                d.total_gb,
                d.used_gb,
                d.usage_percent()
            )
        })
        .collect();
    let nets: Vec<String> = s
        .network
        .iter()
        .map(|n| {
            format!(
                "{{\"interface\":\"{}\",\"rx_bytes\":{},\"tx_bytes\":{}}}",
                esc_json(&n.interface),
                n.rx_bytes,
                n.tx_bytes
            )
        })
        .collect();
    let alert_items: Vec<String> = alerts
        .iter()
        .map(|a| {
            format!(
                "{{\"target\":\"{}\",\"severity\":\"{:?}\",\"message\":\"{}\",\"value\":{:.2}}}",
                esc_json(&a.target),
                a.severity,
                esc_json(&a.message),
                a.value
            )
        })
        .collect();

    format!(
        "{{\"hostname\":\"{}\",\"os\":\"{}\",\"arch\":\"{}\",\"uptime_secs\":{},\"timestamp_unix\":{},\"cpu\":{{\"usage_percent\":{:.2},\"logical_cores\":{},\"load_avg_1m\":{:.2}}},\"memory\":{{\"total_mb\":{},\"used_mb\":{},\"free_mb\":{},\"usage_percent\":{:.2}}},\"disks\":[{}],\"network\":[{}],\"alerts\":[{}]}}",
        esc_json(&s.hostname),
        esc_json(&s.os),
        esc_json(&s.arch),
        s.uptime_secs,
        s.timestamp_unix,
        s.cpu.usage_percent,
        s.cpu.logical_cores,
        s.cpu.load_avg_1m,
        s.memory.total_mb,
        s.memory.used_mb,
        s.memory.free_mb,
        s.memory.usage_percent(),
        disks.join(","),
        nets.join(","),
        alert_items.join(",")
    )
}

pub fn render_prometheus(s: &HostSnapshot) -> String {
    let host = esc_prom(&s.hostname);
    let mut out = String::new();
    out.push_str("# HELP syspulse_cpu_usage_percent Estimated CPU usage percentage\n");
    out.push_str("# TYPE syspulse_cpu_usage_percent gauge\n");
    out.push_str(&format!(
        "syspulse_cpu_usage_percent{{host=\"{}\",os=\"{}\"}} {:.2}\n",
        host, s.os, s.cpu.usage_percent
    ));
    out.push_str("# HELP syspulse_memory_used_mb Used physical memory in MB\n");
    out.push_str("# TYPE syspulse_memory_used_mb gauge\n");
    out.push_str(&format!(
        "syspulse_memory_used_mb{{host=\"{}\"}} {}\n",
        host, s.memory.used_mb
    ));
    out.push_str("# HELP syspulse_memory_total_mb Total physical memory in MB\n");
    out.push_str("# TYPE syspulse_memory_total_mb gauge\n");
    out.push_str(&format!(
        "syspulse_memory_total_mb{{host=\"{}\"}} {}\n",
        host, s.memory.total_mb
    ));
    out.push_str("# HELP syspulse_uptime_seconds Host uptime in seconds\n");
    out.push_str("# TYPE syspulse_uptime_seconds counter\n");
    out.push_str(&format!(
        "syspulse_uptime_seconds{{host=\"{}\"}} {}\n",
        host, s.uptime_secs
    ));
    for d in &s.disks {
        out.push_str(&format!(
            "syspulse_disk_usage_percent{{host=\"{}\",mount=\"{}\"}} {:.2}\n",
            host,
            esc_prom(&d.mount),
            d.usage_percent()
        ));
    }
    for n in &s.network {
        out.push_str(&format!(
            "syspulse_net_rx_bytes{{host=\"{}\",interface=\"{}\"}} {}\n",
            host,
            esc_prom(&n.interface),
            n.rx_bytes
        ));
        out.push_str(&format!(
            "syspulse_net_tx_bytes{{host=\"{}\",interface=\"{}\"}} {}\n",
            host,
            esc_prom(&n.interface),
            n.tx_bytes
        ));
    }
    out
}
