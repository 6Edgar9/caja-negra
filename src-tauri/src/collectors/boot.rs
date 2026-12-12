use crate::collectors::EventCollector;
use crate::models::{AppResult, Event};

pub struct BootCollector;

impl EventCollector for BootCollector {
    fn name(&self) -> &'static str {
        "boot"
    }

    fn poll(&self) -> AppResult<Vec<Event>> {
        #[cfg(target_os = "windows")]
        {
            crate::collectors::windows::boot::collect_boot_events()
        }
        #[cfg(not(target_os = "windows"))]
        {
            Ok(vec![])
        }
    }
}
