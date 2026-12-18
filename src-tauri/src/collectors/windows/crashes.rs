use serde::Deserialize;
use serde_json::json;

use crate::models::{AppError, AppResult, Event};

#[derive(Debug, Deserialize)]
struct WinCrashEvent {
    #[serde(rename = "Id")]
    id: u32,
    #[serde(rename = "TimeCreated")]
    time_created: String,
    #[serde(rename = "ProviderName")]
    provider_name: Option<String>,
    #[serde(rename = "AppName")]
    app_name: Option<String>,
    #[serde(rename = "ModuleName")]
    module_name: Option<String>,
    #[serde(rename = "Message")]
    message: Option<String>,
}

/// Lee Application Event Log filtrando EventID 1000 (Application Error) y 1001 (WER).
#[cfg(target_os = "windows")]
pub fn collect_crash_events() -> AppResult<Vec<Event>> {
    use crate::collectors::windows::run_powershell;

    let script = r#"
$events = Get-WinEvent -FilterHashtable @{LogName='Application'; Id=1000,1001} -MaxEvents 50 -ErrorAction SilentlyContinue |
  ForEach-Object {
    $app = $null
    $mod = $null
    if ($_.Properties.Count -ge 4 -and $_.Id -eq 1000) {
      $app = [string]$_.Properties[0].Value
      $mod = [string]$_.Properties[3].Value
    } elseif ($_.Properties.Count -ge 6 -and $_.Id -eq 1001) {
      $app = [string]$_.Properties[5].Value
    }
    [PSCustomObject]@{
      Id = $_.Id
      TimeCreated = $_.TimeCreated.ToUniversalTime().ToString('o')
      ProviderName = $_.ProviderName
      AppName = $app
      ModuleName = $mod
      Message = ($_.Message -replace '\r?\n', ' ')
    }
  }
if ($events) { @($events) | ConvertTo-Json -Compress -Depth 2 }
"#;

    let Some(raw) = run_powershell(script) else {
        return Ok(Vec::new());
    };
    parse_crashes_json(&raw)
}

#[cfg(not(target_os = "windows"))]
pub fn collect_crash_events() -> AppResult<Vec<Event>> {
    Ok(Vec::new())
}

/// Parsea JSON de eventos 1000/1001 a eventos `crash` con aplicación y módulo.
pub fn parse_crashes_json(raw: &str) -> AppResult<Vec<Event>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let entries = parse_object_or_array::<WinCrashEvent>(trimmed)?;
    let mut events = Vec::new();

    for entry in entries {
        if entry.id != 1000 && entry.id != 1001 {
            continue;
        }
        let detail: String = entry
            .message
            .unwrap_or_default()
            .chars()
            .take(200)
            .collect();
        let is_live_kernel = entry.id == 1001 && detail.contains("LiveKernelEvent");
        let raw_app = entry
            .app_name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let app = if is_live_kernel {
            "Windows Kernel (LiveKernelEvent)".into()
        } else {
            raw_app.clone().unwrap_or_else(|| "desconocida".into())
        };
        let module = entry
            .module_name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "desconocido".into());
        let provider = entry.provider_name.unwrap_or_else(|| "Application Error".into());
        let severity = if entry.id == 1000 { "error" } else { "warning" };
        let summary = if is_live_kernel {
            match raw_app {
                Some(code) => format!("LiveKernelEvent (código {code})"),
                None => "LiveKernelEvent detectado".into(),
            }
        } else if module == "desconocido" {
            format!("Crash en {app} (EventID {})", entry.id)
        } else {
            format!("Crash en {app} · módulo {module} (EventID {})", entry.id)
        };

        let payload = json!({
            "summary": summary,
            "event_id": entry.id,
            "provider": provider,
            "app": app,
            "module": module,
            "message": detail,
        });

        events.push(Event::new(
            entry.time_created,
            "crash",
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
    fn parses_crashes_json_and_inserts_into_sqlite() {
        let sample = r#"[
            {
                "Id":1000,
                "TimeCreated":"2026-12-19T12:00:00Z",
                "ProviderName":"Application Error",
                "AppName":"chrome.exe",
                "ModuleName":"ntdll.dll",
                "Message":"Faulting application name: chrome.exe, faulting module name: ntdll.dll"
            },
            {
                "Id":1001,
                "TimeCreated":"2026-12-19T12:01:00Z",
                "ProviderName":"Windows Error Reporting",
                "AppName":"chrome.exe",
                "ModuleName":"",
                "Message":"Fault bucket 12345"
            }
        ]"#;

        let events = parse_crashes_json(sample).expect("parse crashes json");
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].event_type, "crash");
        assert_eq!(events[0].severity, "error");
        assert!(events[0].payload_json.contains("chrome.exe"));
        assert!(events[0].payload_json.contains("ntdll.dll"));
        assert_eq!(events[1].severity, "warning");

        let db = Database::open_in_memory().expect("open db");
        assert_eq!(db.insert_events(&events).expect("insert"), 2);

        let stored = db
            .list_events(&EventFilter {
                event_type: Some("crash".into()),
                ..Default::default()
            })
            .expect("list crashes");
        assert_eq!(stored.len(), 2);
    }

    #[test]
    fn formats_live_kernel_event_summary_clearly() {
        let sample = r#"{
            "Id":1001,
            "TimeCreated":"2026-12-20T01:42:01Z",
            "ProviderName":"Windows Error Reporting",
            "AppName":"15e",
            "ModuleName":"",
            "Message":"Depósito con errores , tipo 0 Nombre de evento: LiveKernelEvent"
        }"#;

        let events = parse_crashes_json(sample).expect("parse live kernel event");
        assert_eq!(events.len(), 1);
        assert!(events[0].payload_json.contains("LiveKernelEvent (código 15e)"));
        assert!(events[0].payload_json.contains("Windows Kernel (LiveKernelEvent)"));
    }
}
