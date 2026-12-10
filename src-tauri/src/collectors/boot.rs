use chrono::{DateTime, Utc};
use serde_json::json;
use sysinfo::System;

use crate::collectors::EventCollector;
use crate::models::{AppResult, Event};

pub struct BootCollector;

impl EventCollector for BootCollector {
    fn name(&self) -> &'static str {
        "boot"
    }

    fn collect(&self) -> AppResult<Vec<Event>> {
        let boot_epoch = System::boot_time() as i64;
        let timestamp = DateTime::<Utc>::from_timestamp(boot_epoch, 0)
            .unwrap_or_else(Utc::now)
            .to_rfc3339();
        let uptime_seconds = System::uptime();
        let host = System::host_name().unwrap_or_else(|| "desconocido".into());
        let os_name = System::name().unwrap_or_else(|| std::env::consts::OS.into());
        let os_version = System::os_version().unwrap_or_default();

        let payload = json!({
            "summary": format!("Arranque del sistema en {host} ({os_name} {os_version})").trim(),
            "host": host,
            "os": os_name,
            "os_version": os_version,
            "boot_epoch": boot_epoch,
            "uptime_snapshot_seconds": uptime_seconds,
        });

        Ok(vec![Event::new(
            timestamp,
            "boot",
            "info",
            payload.to_string(),
            "sysinfo",
        )])
    }
}
