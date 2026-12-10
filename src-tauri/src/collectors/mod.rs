pub mod battery;
pub mod boot;
pub mod crashes;
pub mod installs;

use std::thread;
use std::time::Duration;

use chrono::Utc;

use crate::db::Database;
use crate::models::{AppResult, CollectionSummary, Event};

/// Interfaz común para cada colector de eventos en `src-tauri/src/collectors/`.
pub trait EventCollector: Send + Sync {
    fn name(&self) -> &'static str;
    fn collect(&self) -> AppResult<Vec<Event>>;
}

pub fn default_collectors() -> Vec<Box<dyn EventCollector>> {
    vec![
        Box::new(boot::BootCollector),
        Box::new(battery::BatteryCollector),
        Box::new(installs::InstallsCollector),
        Box::new(crashes::CrashesCollector),
    ]
}

/// Ejecuta una pasada única de todos los colectores y persiste los eventos nuevos.
pub fn run_once(db: &Database) -> CollectionSummary {
    let mut inserted = 0;
    let mut errors = Vec::new();

    for collector in default_collectors() {
        match collector.collect() {
            Ok(events) => match db.insert_events(&events) {
                Ok(count) => inserted += count,
                Err(err) => errors.push(format!("{}: {err}", collector.name())),
            },
            Err(err) => errors.push(format!("{}: {err}", collector.name())),
        }
    }

    CollectionSummary {
        inserted,
        errors,
        ran_at: Utc::now().to_rfc3339(),
    }
}

/// Arranca un daemon ligero en un hilo secundario que recolecta eventos periódicamente.
pub fn start_background_daemon(db: Database, interval: Duration) {
    thread::Builder::new()
        .name("caja-negra-daemon".into())
        .spawn(move || loop {
            let summary = run_once(&db);
            if !summary.errors.is_empty() {
                eprintln!("[caja-negra daemon] errores: {:?}", summary.errors);
            }
            thread::sleep(interval);
        })
        .expect("no se pudo iniciar el hilo del daemon");
}
