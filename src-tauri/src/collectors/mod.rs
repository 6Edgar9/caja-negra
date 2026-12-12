pub mod battery;
pub mod boot;
pub mod crashes;
pub mod installs;
pub mod resources;
pub mod windows;

use std::thread;
use std::time::Duration;

use chrono::Utc;

use crate::db::Database;
use crate::models::{AppResult, CollectionSummary, Event};

/// Interfaz común para cada colector de eventos en `src-tauri/src/collectors/`.
pub trait EventCollector: Send + Sync {
    fn name(&self) -> &'static str;
    fn poll(&self) -> AppResult<Vec<Event>>;
}

pub fn event_collectors() -> Vec<Box<dyn EventCollector>> {
    vec![
        Box::new(boot::BootCollector),
        Box::new(battery::BatteryCollector),
        Box::new(installs::InstallsCollector),
        Box::new(crashes::CrashesCollector),
    ]
}

/// Ejecuta una pasada única de los colectores de eventos y recursos.
pub fn run_once(db: &Database) -> CollectionSummary {
    let mut collectors = event_collectors();
    collectors.push(Box::new(resources::ResourcesCollector::with_defaults()));
    run_collectors(db, &collectors)
}

fn run_collectors(db: &Database, collectors: &[Box<dyn EventCollector>]) -> CollectionSummary {
    let mut inserted = 0;
    let mut errors = Vec::new();

    for collector in collectors {
        match collector.poll() {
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

/// Arranca dos hilos daemon ligeros:
/// - eventos del sistema (`installs`, `boot`, `crashes`, `battery`) cada `events_interval` (60 s),
/// - muestreo de recursos (`resources`) cada `resources_interval` (10 s).
pub fn start_background_daemon(
    db: Database,
    events_interval: Duration,
    resources_interval: Duration,
) {
    let events_db = db.clone();
    thread::Builder::new()
        .name("caja-negra-events".into())
        .spawn(move || {
            let collectors = event_collectors();
            loop {
                let summary = run_collectors(&events_db, &collectors);
                if !summary.errors.is_empty() {
                    eprintln!("[caja-negra events] errores: {:?}", summary.errors);
                }
                thread::sleep(events_interval);
            }
        })
        .expect("no se pudo iniciar el hilo de eventos");

    thread::Builder::new()
        .name("caja-negra-resources".into())
        .spawn(move || {
            let collectors: Vec<Box<dyn EventCollector>> =
                vec![Box::new(resources::ResourcesCollector::with_defaults())];
            loop {
                let summary = run_collectors(&db, &collectors);
                if !summary.errors.is_empty() {
                    eprintln!("[caja-negra resources] errores: {:?}", summary.errors);
                }
                thread::sleep(resources_interval);
            }
        })
        .expect("no se pudo iniciar el hilo de recursos");
}

#[cfg(target_os = "windows")]
pub(crate) fn run_hidden_command(program: &str, args: &[&str]) -> Option<String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(not(target_os = "windows"))]
#[allow(dead_code)]
pub(crate) fn run_hidden_command(program: &str, args: &[&str]) -> Option<String> {
    use std::process::Command;

    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
