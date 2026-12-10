use tauri::State;

use crate::collectors;
use crate::db::Database;
use crate::models::{CollectionSummary, Event, EventFilter};
use crate::report::generate_markdown_report;

#[tauri::command]
pub fn get_events(db: State<'_, Database>, filter: Option<EventFilter>) -> Result<Vec<Event>, String> {
    db.list_events(&filter.unwrap_or_default())
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn export_markdown_report(
    db: State<'_, Database>,
    filter: Option<EventFilter>,
) -> Result<String, String> {
    let events = db
        .list_events(&filter.unwrap_or_default())
        .map_err(|err| err.to_string())?;
    Ok(generate_markdown_report(&events))
}

#[tauri::command]
pub fn run_collection_now(db: State<'_, Database>) -> Result<CollectionSummary, String> {
    Ok(collectors::run_once(db.inner()))
}
