use crate::collectors::EventCollector;
use crate::models::{AppResult, Event};

pub struct InstallsCollector;

impl EventCollector for InstallsCollector {
    fn name(&self) -> &'static str {
        "installs"
    }

    fn poll(&self) -> AppResult<Vec<Event>> {
        #[cfg(target_os = "windows")]
        {
            crate::collectors::windows::installs::collect_installs()
        }
        #[cfg(not(target_os = "windows"))]
        {
            Ok(vec![])
        }
    }
}
