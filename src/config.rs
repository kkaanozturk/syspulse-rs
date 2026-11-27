use crate::watchdog::ThresholdConfig;
use std::fs;
use std::path::Path;

pub fn parse_thresholds(raw: &str) -> ThresholdConfig {
    let mut cfg = ThresholdConfig::default();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            if let Ok(num) = v.trim().parse::<f64>() {
                match k.trim() {
                    "cpu_warn" => cfg.cpu_warn = num,
                    "cpu_crit" => cfg.cpu_crit = num,
                    "mem_warn" => cfg.mem_warn = num,
                    "mem_crit" => cfg.mem_crit = num,
                    "disk_warn" => cfg.disk_warn = num,
                    "disk_crit" => cfg.disk_crit = num,
                    _ => {}
                }
            }
        }
    }
    cfg
}

pub fn load_thresholds(path: &Path) -> Result<ThresholdConfig, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("failed to read config {}: {}", path.display(), e))?;
    Ok(parse_thresholds(&content))
}
