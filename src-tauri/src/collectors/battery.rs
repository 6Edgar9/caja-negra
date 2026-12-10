use chrono::Utc;
use serde_json::json;

use crate::collectors::EventCollector;
use crate::models::{AppResult, Event};

pub struct BatteryCollector;

impl EventCollector for BatteryCollector {
    fn name(&self) -> &'static str {
        "battery"
    }

    fn collect(&self) -> AppResult<Vec<Event>> {
        Ok(read_battery_events())
    }
}

#[cfg(target_os = "windows")]
fn read_battery_events() -> Vec<Event> {
    use crate::collectors::run_hidden_command;

    let script = "Get-CimInstance -ClassName Win32_Battery -ErrorAction SilentlyContinue | Select-Object -First 1 EstimatedChargeRemaining,BatteryStatus | ConvertTo-Json -Compress";
    let Some(raw) = run_hidden_command("powershell", &["-NoProfile", "-NonInteractive", "-Command", script]) else {
        return Vec::new();
    };
    if raw.is_empty() {
        return Vec::new();
    }
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Vec::new();
    };
    let charge = parsed.get("EstimatedChargeRemaining").and_then(|v| v.as_u64());
    let status = parsed.get("BatteryStatus").and_then(|v| v.as_u64()).unwrap_or(0);
    let Some(percent) = charge else {
        return Vec::new();
    };

    let severity = if percent <= 15 { "warning" } else { "info" };
    let state = match status {
        1 => "descargando",
        2 => "conectada / AC",
        6 | 7 | 8 | 9 => "cargando",
        _ => "desconocido",
    };

    let payload = json!({
        "summary": format!("Batería al {percent}% ({state})"),
        "percent": percent,
        "status_code": status,
        "state": state,
    });

    vec![Event::new(
        Utc::now().to_rfc3339(),
        "battery",
        severity,
        payload.to_string(),
        "windows_wmi",
    )]
}

#[cfg(target_os = "linux")]
fn read_battery_events() -> Vec<Event> {
    let base = std::path::Path::new("/sys/class/power_supply");
    let Ok(entries) = std::fs::read_dir(base) else {
        return Vec::new();
    };

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("BAT") {
            continue;
        }
        let path = entry.path();
        let capacity = std::fs::read_to_string(path.join("capacity"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok());
        let status = std::fs::read_to_string(path.join("status"))
            .unwrap_or_else(|_| "unknown".into())
            .trim()
            .to_string();

        if let Some(percent) = capacity {
            let severity = if percent <= 15 { "warning" } else { "info" };
            let payload = json!({
                "summary": format!("Batería ({name}) al {percent}% ({status})"),
                "percent": percent,
                "state": status,
                "device": name,
            });
            return vec![Event::new(
                Utc::now().to_rfc3339(),
                "battery",
                severity,
                payload.to_string(),
                "sysfs_power_supply",
            )];
        }
    }

    Vec::new()
}

#[cfg(target_os = "macos")]
fn read_battery_events() -> Vec<Event> {
    use crate::collectors::run_hidden_command;

    let Some(output) = run_hidden_command("pmset", &["-g", "batt"]) else {
        return Vec::new();
    };
    let line = output
        .lines()
        .find(|l| l.contains('%'))
        .map(str::trim)
        .unwrap_or_default();
    if line.is_empty() {
        return Vec::new();
    }

    let percent = line
        .split('%')
        .next()
        .and_then(|part| part.split_whitespace().last())
        .and_then(|num| num.parse::<u64>().ok());
    let severity = if percent.is_some_and(|p| p <= 15) {
        "warning"
    } else {
        "info"
    };

    let payload = json!({
        "summary": format!("Estado de batería: {line}"),
        "percent": percent,
        "raw": line,
    });

    vec![Event::new(
        Utc::now().to_rfc3339(),
        "battery",
        severity,
        payload.to_string(),
        "pmset",
    )]
}
