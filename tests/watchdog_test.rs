use syspulse_rs::config::parse_thresholds;
use syspulse_rs::format::{render_json, render_prometheus, render_table};
use syspulse_rs::metrics::{CpuStats, DiskStats, HostSnapshot, MemoryStats, NetworkStats};
use syspulse_rs::watchdog::{evaluate, Severity};

fn sample_snapshot() -> HostSnapshot {
    HostSnapshot {
        hostname: "prod-node-01".into(),
        os: "linux".into(),
        arch: "x86_64".into(),
        uptime_secs: 86400,
        timestamp_unix: 1762000000,
        cpu: CpuStats {
            usage_percent: 93.5,
            logical_cores: 8,
            load_avg_1m: 7.48,
        },
        memory: MemoryStats {
            total_mb: 16000,
            used_mb: 13600,
            free_mb: 2400,
        },
        disks: vec![DiskStats {
            mount: "/".into(),
            total_gb: 200,
            used_gb: 192,
        }],
        network: vec![NetworkStats {
            interface: "eth0".into(),
            rx_bytes: 123456,
            tx_bytes: 654321,
        }],
    }
}

#[test]
fn test_watchdog_triggers_warning_and_critical() {
    let snap = sample_snapshot();
    let cfg = parse_thresholds("cpu_warn = 70\ncpu_crit = 90\nmem_warn = 80\nmem_crit = 95\ndisk_warn = 80\ndisk_crit = 95\n");
    let alerts = evaluate(&snap, &cfg);
    assert_eq!(alerts.len(), 3);
    assert_eq!(alerts[0].severity, Severity::Critical);
    assert_eq!(alerts[1].severity, Severity::Warning);
    assert_eq!(alerts[2].severity, Severity::Critical);
}

#[test]
fn test_renderers_produce_valid_output() {
    let snap = sample_snapshot();
    let cfg = parse_thresholds("");
    let alerts = evaluate(&snap, &cfg);

    let table = render_table(&snap, &alerts);
    assert!(table.contains("prod-node-01"));
    assert!(table.contains("93.5%"));

    let json = render_json(&snap, &alerts);
    assert!(json.starts_with('{') && json.ends_with('}'));
    assert!(json.contains("\"hostname\":\"prod-node-01\""));

    let prom = render_prometheus(&snap);
    assert!(prom.contains("syspulse_cpu_usage_percent{host=\"prod-node-01\",os=\"linux\"} 93.50"));
    assert!(prom.contains("syspulse_net_rx_bytes{host=\"prod-node-01\",interface=\"eth0\"} 123456"));
}
