pub mod collectors;
mod commands;
pub mod db;
pub mod models;
pub mod report;

use std::time::Duration;

use tauri::Manager;

use crate::db::Database;

/// Intervalo de muestreo del daemon ligero (5 minutos).
const COLLECTION_INTERVAL: Duration = Duration::from_secs(300);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_dir = app.path().app_data_dir()?;
            let db_path = app_dir.join("caja_negra.sqlite3");
            let db = Database::open(&db_path)?;

            collectors::start_background_daemon(db.clone(), COLLECTION_INTERVAL);
            app.manage(db);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_events,
            commands::export_markdown_report,
            commands::run_collection_now,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Caja Negra");
}
