# syspulse-rs

Zero-dependency cross-platform (**Linux** & **Windows**) system telemetry collector, threshold watchdog, and **Prometheus** exporter written in Rust.

## Features

- **Cross-Platform Collection:** Native `/proc` + `df` parsing on Linux and CIM/PowerShell adapters on Windows.
- **Zero External Crates:** Compiles fast with only Rust `std` — no supply-chain bloat.
- **Multiple Output Formats:** Human-readable table, JSON, and Prometheus text exposition (`--format table|json|prom`).
- **Threshold Watchdog:** Configurable warning/critical thresholds for CPU, memory, and mounted disks (`--strict` exits non-zero on critical alerts for CI/cron).
- **Built-in HTTP Exporter:** Lightweight `/metrics`, `/snapshot`, and `/health` endpoints (`--serve 0.0.0.0:9108`).
- **Production Ready:** Multi-stage `Dockerfile`, `docker-compose.yml` with Prometheus, hardened `systemd` unit, and Windows install script.

## Quick Start

```bash
# Build & test
cargo test
cargo build --release

# Single snapshot (table)
./target/release/syspulse

# JSON output with custom thresholds
./target/release/syspulse --format json --config examples/syspulse.toml --strict

# Start Prometheus exporter
./target/release/syspulse --serve 0.0.0.0:9108
```

## Docker Compose

```bash
docker compose up -d --build
# Metrics: http://localhost:9108/metrics
# Prometheus UI: http://localhost:9090
```

## License

MIT
