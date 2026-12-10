use crate::collectors::EventCollector;
use crate::models::{AppResult, Event};

pub struct InstallsCollector;

impl EventCollector for InstallsCollector {
    fn name(&self) -> &'static str {
        "installs"
    }

    fn collect(&self) -> AppResult<Vec<Event>> {
        Ok(vec![])
    }
}
