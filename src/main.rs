use std::env;
use std::path::PathBuf;
use std::process;
use std::thread;
use std::time::Duration;
use syspulse_rs::collector::collect_snapshot;
use syspulse_rs::config::load_thresholds;
use syspulse_rs::exporter::serve;
use syspulse_rs::format::{render_json, render_prometheus, render_table};
use syspulse_rs::watchdog::{evaluate, Severity, ThresholdConfig};

#[derive(Debug, PartialEq)]
enum OutputFormat {
    Table,
    Json,
    Prometheus,
}

fn print_help() {
    println!(
        "syspulse-rs v0.1.0 - Cross-platform Linux/Windows telemetry & Prometheus exporter

USAGE:
    syspulse [OPTIONS]

OPTIONS:
    --format <table|json|prom>   Output format (default: table)
    --interval <seconds>         Continuous watch mode interval
    --serve <addr:port>          Start HTTP exporter (e.g. 0.0.0.0:9108)
    --config <path>              Threshold config file (.toml/.ini)
    --strict                     Exit with non-zero code on Critical alerts
    -h, --help                   Show this help message"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut format = OutputFormat::Table;
    let mut interval: Option<u64> = None;
    let mut serve_addr: Option<String> = None;
    let mut config_path: Option<PathBuf> = None;
    let mut strict = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "--format" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    format = match v.as_str() {
                        "json" => OutputFormat::Json,
                        "prom" | "prometheus" => OutputFormat::Prometheus,
                        _ => OutputFormat::Table,
                    };
                }
            }
            "--interval" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    interval = v.parse::<u64>().ok();
                }
            }
            "--serve" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    serve_addr = Some(v.clone());
                }
            }
            "--config" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    config_path = Some(PathBuf::from(v));
                }
            }
            "--strict" => strict = true,
            other => {
                eprintln!("unknown option: {}", other);
                process::exit(2);
            }
        }
        i += 1;
    }

    let cfg = match config_path {
        Some(ref p) => load_thresholds(p).unwrap_or_else(|e| {
            eprintln!("error: {}", e);
            process::exit(2);
        }),
        None => ThresholdConfig::default(),
    };

    if let Some(addr) = serve_addr {
        if let Err(e) = serve(&addr, cfg) {
            eprintln!("error: {}", e);
            process::exit(1);
        }
        return;
    }

    loop {
        let snap = collect_snapshot();
        let alerts = evaluate(&snap, &cfg);
        let rendered = match format {
            OutputFormat::Table => render_table(&snap, &alerts),
            OutputFormat::Json => render_json(&snap, &alerts),
            OutputFormat::Prometheus => render_prometheus(&snap),
        };
        print!("{}", rendered);

        if strict && alerts.iter().any(|a| a.severity == Severity::Critical) {
            process::exit(1);
        }

        match interval {
            Some(secs) if secs > 0 => thread::sleep(Duration::from_secs(secs)),
            _ => break,
        }
    }
}
