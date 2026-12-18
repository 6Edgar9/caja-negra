use std::collections::HashSet;

use serde::Deserialize;
use serde_json::json;

use crate::models::{AppError, AppResult, Event};

/// Timestamp determinístico para instalaciones sin `InstallDate` en el Registro,
/// evitando duplicados en SQLite en cada ciclo de polling.
const UNKNOWN_INSTALL_TIMESTAMP: &str = "1970-01-01T00:00:00Z";

#[derive(Debug, Deserialize)]
struct RegistryInstallEntry {
    #[serde(rename = "DisplayName")]
    display_name: Option<String>,
    #[serde(rename = "DisplayVersion")]
    display_version: Option<String>,
    #[serde(rename = "InstallDate")]
    install_date: Option<String>,
    #[serde(rename = "Publisher")]
    publisher: Option<String>,
}

/// Lee las ramas Uninstall de HKLM (64 y 32 bits) y HKCU mediante PowerShell.
#[cfg(target_os = "windows")]
pub fn collect_installs() -> AppResult<Vec<Event>> {
    use crate::collectors::windows::run_powershell;

    let script = r#"
$paths = @(
  'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$items = Get-ItemProperty -Path $paths -ErrorAction SilentlyContinue |
  Where-Object { $_.DisplayName } |
  Select-Object DisplayName, DisplayVersion, InstallDate, Publisher
if ($items) { @($items) | ConvertTo-Json -Compress -Depth 2 }
"#;

    let Some(raw) = run_powershell(script) else {
        return Ok(Vec::new());
    };
    parse_installs_json(&raw)
}

#[cfg(not(target_os = "windows"))]
pub fn collect_installs() -> AppResult<Vec<Event>> {
    Ok(Vec::new())
}

/// Parsea la salida JSON del registro Uninstall y deduplica por `(name, version)`.
pub fn parse_installs_json(raw: &str) -> AppResult<Vec<Event>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let entries = parse_object_or_array::<RegistryInstallEntry>(trimmed)?;
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut events = Vec::new();

    for entry in entries {
        let Some(name) = entry.display_name.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        else {
            continue;
        };
        let version = entry
            .display_version
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        // Deduplicación estricta por (name, version).
        let dedup_key = (name.to_lowercase(), version.to_lowercase());
        if !seen.insert(dedup_key) {
            continue;
        }

        let publisher = entry
            .publisher
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let raw_date = entry
            .install_date
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let timestamp =
            normalize_install_date(&raw_date).unwrap_or_else(|| UNKNOWN_INSTALL_TIMESTAMP.into());

        let summary = if version.is_empty() || name.ends_with(&version) {
            format!("Instalado: {name}")
        } else {
            format!("Instalado: {name} {version}")
        };

        let payload = json!({
            "summary": summary,
            "name": name,
            "version": version,
            "install_date": raw_date,
            "publisher": publisher,
        });

        events.push(Event::new(
            timestamp,
            "install",
            "info",
            payload.to_string(),
            "windows_registry",
        ));
    }

    Ok(events)
}

/// Convierte fechas `YYYYMMDD` del registro de Windows a RFC 3339 UTC.
fn normalize_install_date(value: &str) -> Option<String> {
    if value.len() == 8 && value.chars().all(|c| c.is_ascii_digit()) {
        let y = &value[0..4];
        let m = &value[4..6];
        let d = &value[6..8];
        return Some(format!("{y}-{m}-{d}T00:00:00Z"));
    }
    None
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
    fn parses_installs_json_deduplicates_and_inserts_into_sqlite() {
        let sample = r#"[
            {"DisplayName":"Mozilla Firefox","DisplayVersion":"135.0","InstallDate":"20261201","Publisher":"Mozilla"},
            {"DisplayName":"Mozilla Firefox","DisplayVersion":"135.0","InstallDate":"20261202","Publisher":"Mozilla"},
            {"DisplayName":"7-Zip","DisplayVersion":"24.09","InstallDate":"20261210","Publisher":"Igor Pavlov"}
        ]"#;

        let events = parse_installs_json(sample).expect("parse installs json");
        assert_eq!(events.len(), 2, "debe deduplicar por (name, version)");
        assert_eq!(events[0].event_type, "install");
        assert_eq!(events[0].timestamp, "2026-12-01T00:00:00Z");

        let db = Database::open_in_memory().expect("open db");
        assert_eq!(db.insert_events(&events).expect("insert"), 2);

        let stored = db.list_events(&EventFilter::default()).expect("list");
        assert_eq!(stored.len(), 2);
    }

    #[test]
    fn installs_without_date_use_deterministic_timestamp_and_do_not_duplicate_across_polls() {
        let sample = r#"[
            {"DisplayName":"StarUML 7.0.0","DisplayVersion":"7.0.0","InstallDate":"","Publisher":"MKLabs"}
        ]"#;

        let first = parse_installs_json(sample).expect("first parse");
        let second = parse_installs_json(sample).expect("second parse");
        assert_eq!(first[0].timestamp, UNKNOWN_INSTALL_TIMESTAMP);
        assert!(first[0].payload_json.contains("Instalado: StarUML 7.0.0"));
        assert!(!first[0].payload_json.contains("7.0.0 7.0.0"));

        let db = Database::open_in_memory().expect("open db");
        assert_eq!(db.insert_events(&first).expect("first insert"), 1);
        assert_eq!(db.insert_events(&second).expect("second insert"), 0);
    }
}
