use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection};

use crate::models::{AppResult, Event, EventFilter};

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp TEXT NOT NULL,
    type TEXT NOT NULL,
    severity TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    source TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_events_timestamp ON events (timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_events_type ON events (type);

-- Evita duplicados idénticos cuando un colector relee logs del SO.
CREATE UNIQUE INDEX IF NOT EXISTS idx_events_dedup
    ON events (timestamp, type, source, payload_json);
"#;

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> AppResult<Self> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.migrate()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.migrate()?;
        Ok(db)
    }

    pub fn migrate(&self) -> AppResult<()> {
        let conn = self.conn.lock().expect("database mutex poisoned");
        conn.execute_batch(SCHEMA_SQL)?;
        Ok(())
    }

    /// Inserta un evento ignorando duplicados exactos. Devuelve `Some(id)` si fue insertado.
    pub fn insert_event(&self, event: &Event) -> AppResult<Option<i64>> {
        let conn = self.conn.lock().expect("database mutex poisoned");
        let changed = conn.execute(
            r#"
            INSERT OR IGNORE INTO events (timestamp, type, severity, payload_json, source)
            VALUES (?1, ?2, ?3, ?4, ?5)
            "#,
            params![
                event.timestamp,
                event.event_type,
                event.severity,
                event.payload_json,
                event.source,
            ],
        )?;
        if changed == 0 {
            Ok(None)
        } else {
            Ok(Some(conn.last_insert_rowid()))
        }
    }

    pub fn insert_events(&self, events: &[Event]) -> AppResult<usize> {
        let mut inserted = 0;
        for event in events {
            if self.insert_event(event)?.is_some() {
                inserted += 1;
            }
        }
        Ok(inserted)
    }

    pub fn list_events(&self, filter: &EventFilter) -> AppResult<Vec<Event>> {
        let conn = self.conn.lock().expect("database mutex poisoned");
        let mut sql = String::from(
            "SELECT id, timestamp, type, severity, payload_json, source FROM events WHERE 1 = 1",
        );
        let mut values: Vec<String> = Vec::new();

        if let Some(event_type) = filter.event_type.as_deref().filter(|v| !v.is_empty() && *v != "all") {
            sql.push_str(" AND type = ?");
            values.push(event_type.to_string());
        }

        if let Some(from) = filter.from_date.as_deref().filter(|v| !v.is_empty()) {
            sql.push_str(" AND timestamp >= ?");
            values.push(normalize_date_bound(from, false));
        }

        if let Some(to) = filter.to_date.as_deref().filter(|v| !v.is_empty()) {
            sql.push_str(" AND timestamp <= ?");
            values.push(normalize_date_bound(to, true));
        }

        sql.push_str(" ORDER BY timestamp DESC, id DESC");
        let limit = filter.limit.unwrap_or(500).min(5_000);
        sql.push_str(&format!(" LIMIT {limit}"));

        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(values.iter()), |row| {
            Ok(Event {
                id: Some(row.get(0)?),
                timestamp: row.get(1)?,
                event_type: row.get(2)?,
                severity: row.get(3)?,
                payload_json: row.get(4)?,
                source: row.get(5)?,
            })
        })?;

        let mut events = Vec::new();
        for row in rows {
            events.push(row?);
        }
        Ok(events)
    }
}

/// Convierte una fecha corta `YYYY-MM-DD` en límite RFC 3339 del día completo.
fn normalize_date_bound(value: &str, end_of_day: bool) -> String {
    if value.len() == 10 && value.chars().nth(4) == Some('-') {
        if end_of_day {
            format!("{value}T23:59:59Z")
        } else {
            format!("{value}T00:00:00Z")
        }
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_read_event_in_sqlite() {
        let db = Database::open_in_memory().expect("open in-memory db");
        let sample = Event::new(
            "2026-12-19T18:30:00Z",
            "boot",
            "info",
            r#"{"uptime_seconds":120,"host":"test-laptop"}"#,
            "sysinfo",
        );

        let id = db
            .insert_event(&sample)
            .expect("insert event")
            .expect("first insert should return id");
        assert!(id > 0);

        // Un duplicado exacto debe ignorarse.
        let duplicate = db.insert_event(&sample).expect("insert duplicate");
        assert!(duplicate.is_none());

        let events = db.list_events(&EventFilter::default()).expect("list events");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, Some(id));
        assert_eq!(events[0].event_type, "boot");
        assert_eq!(events[0].severity, "info");
        assert_eq!(events[0].source, "sysinfo");
    }

    #[test]
    fn filter_events_by_type_and_date_range() {
        let db = Database::open_in_memory().expect("open in-memory db");
        let items = vec![
            Event::new("2026-12-10T08:00:00Z", "boot", "info", "{}", "sysinfo"),
            Event::new("2026-12-15T12:00:00Z", "crash", "error", "{}", "journald"),
            Event::new("2026-12-19T15:00:00Z", "battery", "warning", "{}", "windows_event_log"),
        ];
        assert_eq!(db.insert_events(&items).expect("insert batch"), 3);

        let only_crashes = db
            .list_events(&EventFilter {
                event_type: Some("crash".into()),
                ..Default::default()
            })
            .expect("filter by type");
        assert_eq!(only_crashes.len(), 1);
        assert_eq!(only_crashes[0].source, "journald");

        let range = db
            .list_events(&EventFilter {
                from_date: Some("2026-12-14".into()),
                to_date: Some("2026-12-19".into()),
                ..Default::default()
            })
            .expect("filter by date");
        assert_eq!(range.len(), 2);
    }
}
