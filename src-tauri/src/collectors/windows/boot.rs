use serde::Deserialize;
use serde_json::json;

use crate::models::{AppError, AppResult, Event};

#[derive(Debug, Deserialize)]
struct WinBootEvent {
    #[serde(rename = "Id")]
    id: u32,
    #[serde(rename = "TimeCreated")]
    time_created: String,
    #[serde(rename = "ProviderName")]
    provider_name: Option<String>,
    #[serde(rename = "Message")]
    message: Option<String>,
}

/// Lee los últimos 50 eventos de arranque/apagado/cierre inesperado en Windows System Log.
#[cfg(target_os = "windows")]
pub fn collect_boot_events() -> AppResult<Vec<Event>> {
    use crate::collectors::windows::run_powershell;

    let script = r#"
$events = Get-WinEvent -LogName System -MaxEvents 50 -ErrorAction SilentlyContinue |
  Where-Object { $_.Id -in 6005, 6006, 6008, 41 } |
  ForEach-Object {
    [PSCustomObject]@{
      Id = $_.Id
      TimeCreated = $_.TimeCreated.ToUniversalTime().ToString('o')
      ProviderName = $_.ProviderName
      Message = ($_.Message -replace '\r?\n', ' ')
    }
  }
if ($events) { @($events) | ConvertTo-Json -Compress -Depth 2 }
"#;

    let Some(raw) = run_powershell(script) else {
        return Ok(Vec::new());
    };
    parse_boot_json(&raw)
}

#[cfg(not(target_os = "windows"))]
pub fn collect_boot_events() -> AppResult<Vec<Event>> {
    Ok(Vec::new())
}

/// Parsea JSON de eventos 6005/6006/6008/41 a eventos `boot`, `shutdown` o `crash_boot`.
pub fn parse_boot_json(raw: &str) -> AppResult<Vec<Event>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let entries = parse_object_or_array::<WinBootEvent>(trimmed)?;
    let mut events = Vec::new();

    for entry in entries {
        let (event_type, severity, label) = match entry.id {
            6005 => ("boot", "info", "Arranque del sistema (EventLog iniciado)"),
            6006 => ("shutdown", "info", "Apagado limpio del sistema"),
            6008 => ("crash_boot", "error", "Cierre inesperado detectado"),
            41 => ("crash_boot", "critical", "Kernel-Power: reinicio sin apagado limpio"),
            _ => continue,
        };

        let provider = entry.provider_name.unwrap_or_else(|| "System".into());
        let message: String = entry
            .message
            .unwrap_or_default()
            .chars()
            .take(200)
            .collect();
        let summary = if message.is_empty() {
            label.to_string()
        } else {
            format!("{label}: {message}")
        };

        let payload = json!({
            "summary": summary,
            "event_id": entry.id,
            "provider": provider,
        });

        events.push(Event::new(
            entry.time_created,
            event_type,
            severity,
            payload.to_string(),
            "windows_event_log",
        ));
    }

    Ok(events)
}

fn parse_object_or_array<T: for<'de> Deserialize<'de>>(raw: &str) -> AppResult<Vec<T>> {
    let value: serde_json::Value = serde_json::from_str(raw).map_err(AppError::from)?;
    match value {
        serde_json::Value::Array(_) => Ok(serde_json::from_value(value)?),
        serde_json::Value::Object(_) => Ok(vec![serde_json::from_value(value)?]),
        _ => Ok(Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use crate::models::EventFilter;

    #[test]
    fn parses_boot_json_maps_event_ids_and_inserts_into_sqlite() {
        let sample = r#"[
            {"Id":6005,"TimeCreated":"2026-12-19T08:00:00Z","ProviderName":"EventLog","Message":"The Event log service was started."},
            {"Id":6006,"TimeCreated":"2026-12-18T22:00:00Z","ProviderName":"EventLog","Message":"The Event log service was stopped."},
            {"Id":41,"TimeCreated":"2026-12-18T14:10:00Z","ProviderName":"Microsoft-Windows-Kernel-Power","Message":"The system has rebooted without cleanly shutting down first."}
        ]"#;

        let events = parse_boot_json(sample).expect("parse boot json");
        assert_eq!(events.len(), 3);
        assert_eq!(events[0].event_type, "boot");
        assert_eq!(events[1].event_type, "shutdown");
        assert_eq!(events[2].event_type, "crash_boot");
        assert_eq!(events[2].severity, "critical");

        let db = Database::open_in_memory().expect("open db");
        assert_eq!(db.insert_events(&events).expect("insert"), 3);

        let crash_boots = db
            .list_events(&EventFilter {
                event_type: Some("crash_boot".into()),
                ..Default::default()
            })
            .expect("list crash_boot");
        assert_eq!(crash_boots.len(), 1);
    }
}
