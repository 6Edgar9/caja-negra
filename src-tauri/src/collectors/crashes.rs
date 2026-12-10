use crate::collectors::EventCollector;
use crate::models::{AppResult, Event};

pub struct CrashesCollector;

impl EventCollector for CrashesCollector {
    fn name(&self) -> &'static str {
        "crashes"
    }

    fn collect(&self) -> AppResult<Vec<Event>> {
        Ok(vec![])
    }
}
