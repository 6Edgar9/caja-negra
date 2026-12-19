pub mod collectors;
mod commands;
pub mod correlate;
pub mod db;
pub mod models;
pub mod report;

use std::thread;
use std::time::Duration;

use tauri::{Emitter, Manager};

use crate::db::Database;

/// Intervalo de muestreo para eventos del sistema (installs, boot, crashes, battery).
const EVENTS_INTERVAL: Duration = Duration::from_secs(60);
/// Intervalo de muestreo para picos de recursos (CPU, RAM, temperatura).
const RESOURCES_INTERVAL: Duration = Duration::from_secs(10);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_dir = app.path().app_data_dir()?;
            let db_path = app_dir.join("caja_negra.sqlite3");
            let db = Database::open(&db_path)?;

            collectors::start_background_daemon(db.clone(), EVENTS_INTERVAL, RESOURCES_INTERVAL);

            let startup_db = db.clone();
            let app_handle = app.handle().clone();
            thread::Builder::new()
                .name("caja-negra-startup-correlation".into())
                .spawn(move || match correlate::engine::run_startup_correlation(&startup_db) {
                    Ok(count) => {
                        let _ = app_handle.emit("correlation-finished", count);
                    }
                    Err(err) => {
                        eprintln!("[caja-negra correlation] error al iniciar: {err}");
                    }
                })?;

            app.manage(db);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_events,
            commands::export_markdown_report,
            commands::run_collection_now,
            commands::get_findings,
            commands::run_correlation,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Caja Negra");
}
