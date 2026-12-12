use crate::collectors::EventCollector;
use crate::models::{AppResult, Event};

pub struct CrashesCollector;

impl EventCollector for CrashesCollector {
    fn name(&self) -> &'static str {
        "crashes"
    }

    fn poll(&self) -> AppResult<Vec<Event>> {
        #[cfg(target_os = "windows")]
        {
            crate::collectors::windows::crashes::collect_crash_events()
        }
        #[cfg(not(target_os = "windows"))]
        {
            Ok(vec![])
        }
    }
}
