# Changelog

## v0.1.0 (2026-11-08)

- Added cross-platform Linux (`/proc`) and Windows (CIM) telemetry collectors.
- Added threshold watchdog with Warning/Critical alert levels and `--strict` exit codes.
- Added Table, JSON, and Prometheus text exposition formatters.
- Added built-in HTTP exporter (`/metrics`, `/snapshot`, `/health`).
- Added multi-stage Docker build, Docker Compose + Prometheus stack, systemd service, and CI workflow.
