use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Error de base de datos: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Error de serialización: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Error de E/S: {0}")]
    Io(#[from] std::io::Error),
    #[error("Error de colector ({collector}): {message}")]
    Collector { collector: String, message: String },
}

pub type AppResult<T> = Result<T, AppError>;

/// Evento capturado por Caja Negra y almacenado en SQLite.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Event {
    pub id: Option<i64>,
    /// Fecha/hora en RFC 3339 UTC.
    pub timestamp: String,
    /// Uno de: `install`, `crash`, `boot`, `battery`.
    #[serde(rename = "type")]
    pub event_type: String,
    /// Uno de: `info`, `warning`, `error`, `critical`.
    pub severity: String,
    /// Carga útil en JSON con los detalles propios del tipo de evento.
    pub payload_json: String,
    /// Origen del evento (p. ej. `sysinfo`, `windows_event_log`, `journald`, `unified_log`).
    pub source: String,
}

impl Event {
    pub fn new(
        timestamp: impl Into<String>,
        event_type: impl Into<String>,
        severity: impl Into<String>,
        payload_json: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        Self {
            id: None,
            timestamp: timestamp.into(),
            event_type: event_type.into(),
            severity: severity.into(),
            payload_json: payload_json.into(),
            source: source.into(),
        }
    }
}

/// Filtros aplicables a la línea de tiempo y a la exportación Markdown.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EventFilter {
    #[serde(rename = "type")]
    pub event_type: Option<String>,
    pub from_date: Option<String>,
    pub to_date: Option<String>,
    pub limit: Option<usize>,
}

/// Resumen devuelto tras una pasada manual o periódica de los colectores.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionSummary {
    pub inserted: usize,
    pub errors: Vec<String>,
    pub ran_at: String,
}

/// Hallazgo generado por el motor de correlación en lenguaje natural.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Finding {
    pub id: Option<i64>,
    pub rule_id: String,
    /// Uno de: `info`, `warn`, `high`.
    pub severity: String,
    pub title: String,
    pub explanation: String,
    pub evidence_event_ids: Vec<i64>,
    pub window_start: String,
    pub window_end: String,
}
