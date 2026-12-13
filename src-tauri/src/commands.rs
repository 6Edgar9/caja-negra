use tauri::State;

use crate::collectors;
use crate::correlate::{engine, loader};
use crate::db::Database;
use crate::models::{CollectionSummary, Event, EventFilter, Finding};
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

#[tauri::command]
pub fn get_findings(
    db: State<'_, Database>,
    rule_id: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<Finding>, String> {
    db.list_findings(rule_id.as_deref(), limit)
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn run_correlation(
    db: State<'_, Database>,
    filter: Option<EventFilter>,
) -> Result<Vec<Finding>, String> {
    let events = db
        .list_events(&filter.unwrap_or_default())
        .map_err(|err| err.to_string())?;
    let rules = loader::load_all_rules();
    let findings = engine::run_rules(&events, &rules);
    db.insert_findings(&findings).map_err(|err| err.to_string())?;
    db.list_findings(None, None).map_err(|err| err.to_string())
}
