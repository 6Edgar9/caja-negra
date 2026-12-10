use std::collections::BTreeMap;

use chrono::Utc;
use serde_json::Value;

use crate::models::Event;

/// Genera un informe legible en Markdown a partir de los eventos filtrados.
pub fn generate_markdown_report(events: &[Event]) -> String {
    let generated_at = Utc::now().to_rfc3339();
    let mut by_type: BTreeMap<&str, usize> = BTreeMap::new();
    for event in events {
        *by_type.entry(event.event_type.as_str()).or_insert(0) += 1;
    }

    let mut out = String::new();
    out.push_str("# Informe de Caja Negra\n\n");
    out.push_str(&format!("- **Generado:** `{generated_at}`\n"));
    out.push_str(&format!("- **Total de eventos:** {}\n", events.len()));

    if !by_type.is_empty() {
        let summary = by_type
            .iter()
            .map(|(k, v)| format!("`{k}`: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!("- **Por tipo:** {summary}\n"));
    }

    out.push_str("\n## Línea de tiempo\n\n");

    if events.is_empty() {
        out.push_str("_No hay eventos registrados para los filtros seleccionados._\n");
        return out;
    }

    out.push_str("| Fecha (UTC) | Tipo | Severidad | Origen | Detalle |\n");
    out.push_str("| --- | --- | --- | --- | --- |\n");

    for event in events {
        let detail = summarize_payload(&event.payload_json).replace('|', "\\|");
        out.push_str(&format!(
            "| `{}` | `{}` | **{}** | `{}` | {} |\n",
            event.timestamp, event.event_type, event.severity, event.source, detail
        ));
    }

    out
}

fn summarize_payload(payload_json: &str) -> String {
    let Ok(value) = serde_json::from_str::<Value>(payload_json) else {
        return payload_json.trim().to_string();
    };

    match value {
        Value::Object(map) => {
            if let Some(summary) = map.get("summary").and_then(Value::as_str) {
                return summary.to_string();
            }
            if let Some(name) = map.get("name").and_then(Value::as_str) {
                return name.to_string();
            }
            map.iter()
                .take(4)
                .map(|(k, v)| match v {
                    Value::String(s) => format!("{k}={s}"),
                    _ => format!("{k}={v}"),
                })
                .collect::<Vec<_>>()
                .join(", ")
        }
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_markdown_report_from_three_sample_events() {
        let events = vec![
            Event::new(
                "2026-12-19T09:00:00Z",
                "boot",
                "info",
                r#"{"summary":"Arranque del sistema detectado"}"#,
                "sysinfo",
            ),
            Event::new(
                "2026-12-19T10:15:00Z",
                "install",
                "info",
                r#"{"summary":"Instalado Node.js 24"}"#,
                "windows_event_log",
            ),
            Event::new(
                "2026-12-19T11:45:00Z",
                "crash",
                "error",
                r#"{"summary":"Fallo en worker.exe (código 0xc0000005)"}"#,
                "windows_event_log",
            ),
        ];

        let markdown = generate_markdown_report(&events);
        assert!(markdown.contains("# Informe de Caja Negra"));
        assert!(markdown.contains("**Total de eventos:** 3"));
        assert!(markdown.contains("Arranque del sistema detectado"));
        assert!(markdown.contains("Instalado Node.js 24"));
        assert!(markdown.contains("Fallo en worker.exe"));
        assert!(markdown.contains("| `boot` |"));
        assert!(markdown.contains("| `install` |"));
        assert!(markdown.contains("| `crash` |"));
    }
}
