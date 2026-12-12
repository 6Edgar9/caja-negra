use std::sync::Mutex;

use chrono::Utc;
use serde_json::json;
use sysinfo::{Components, System};

use crate::collectors::EventCollector;
use crate::models::{AppResult, Event};

/// Umbrales configurables para registrar solo picos de recursos en SQLite.
#[derive(Debug, Clone, Copy)]
pub struct ResourceThresholds {
    pub cpu_percent: f32,
    pub memory_percent: f64,
    pub temperature_celsius: f32,
}

impl Default for ResourceThresholds {
    fn default() -> Self {
        Self {
            cpu_percent: 85.0,
            memory_percent: 85.0,
            temperature_celsius: 85.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ResourceSample {
    pub cpu_percent: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub memory_percent: f64,
    pub max_temperature_c: Option<f32>,
}

pub struct ResourcesCollector {
    thresholds: ResourceThresholds,
    system: Mutex<System>,
    components: Mutex<Components>,
}

impl ResourcesCollector {
    pub fn new(thresholds: ResourceThresholds) -> Self {
        let mut system = System::new();
        system.refresh_cpu_usage();
        system.refresh_memory();
        let components = Components::new_with_refreshed_list();

        Self {
            thresholds,
            system: Mutex::new(system),
            components: Mutex::new(components),
        }
    }

    pub fn with_defaults() -> Self {
        Self::new(ResourceThresholds::default())
    }
}

impl EventCollector for ResourcesCollector {
    fn name(&self) -> &'static str {
        "resources"
    }

    fn poll(&self) -> AppResult<Vec<Event>> {
        let sample = {
            let mut system = self.system.lock().expect("resources system mutex poisoned");
            system.refresh_cpu_usage();
            system.refresh_memory();

            let cpu_percent = system.global_cpu_usage();
            let memory_used_bytes = system.used_memory();
            let memory_total_bytes = system.total_memory();
            let memory_percent = if memory_total_bytes > 0 {
                (memory_used_bytes as f64 / memory_total_bytes as f64) * 100.0
            } else {
                0.0
            };

            let mut components = self
                .components
                .lock()
                .expect("resources components mutex poisoned");
            components.refresh();
            let max_temperature_c = components
                .iter()
                .map(|c| c.temperature())
                .filter(|t| *t > 0.0)
                .reduce(f32::max);

            ResourceSample {
                cpu_percent,
                memory_used_bytes,
                memory_total_bytes,
                memory_percent,
                max_temperature_c,
            }
        };

        Ok(evaluate_thresholds(sample, self.thresholds, &Utc::now().to_rfc3339())
            .into_iter()
            .collect())
    }
}

/// Evalúa si la muestra supera algún umbral; si no, devuelve `None` para no llenar SQLite.
pub fn evaluate_thresholds(
    sample: ResourceSample,
    thresholds: ResourceThresholds,
    timestamp: &str,
) -> Option<Event> {
    let mut triggers = Vec::new();
    let mut severe = false;

    if sample.cpu_percent >= thresholds.cpu_percent {
        triggers.push(format!("CPU {:.1}%", sample.cpu_percent));
        if sample.cpu_percent >= 95.0 {
            severe = true;
        }
    }
    if sample.memory_percent >= thresholds.memory_percent {
        triggers.push(format!("RAM {:.1}%", sample.memory_percent));
        if sample.memory_percent >= 95.0 {
            severe = true;
        }
    }
    if let Some(temp) = sample.max_temperature_c {
        if temp >= thresholds.temperature_celsius {
            triggers.push(format!("Temp {:.1}°C", temp));
            if temp >= 95.0 {
                severe = true;
            }
        }
    }

    if triggers.is_empty() {
        return None;
    }

    let severity = if severe { "error" } else { "warning" };
    let used_gb = sample.memory_used_bytes as f64 / 1_073_741_824.0;
    let total_gb = sample.memory_total_bytes as f64 / 1_073_741_824.0;

    let payload = json!({
        "summary": format!("Pico de recursos: {}", triggers.join(", ")),
        "cpu_percent": (sample.cpu_percent * 10.0).round() / 10.0,
        "memory_percent": (sample.memory_percent * 10.0).round() / 10.0,
        "memory_used_gb": (used_gb * 100.0).round() / 100.0,
        "memory_total_gb": (total_gb * 100.0).round() / 100.0,
        "max_temperature_c": sample.max_temperature_c,
        "triggers": triggers,
    });

    Some(Event::new(
        timestamp.to_string(),
        "resource_spike",
        severity,
        payload.to_string(),
        "sysinfo",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_normal_sample_and_records_spike_above_threshold() {
        let thresholds = ResourceThresholds::default();

        let normal = ResourceSample {
            cpu_percent: 32.5,
            memory_used_bytes: 8_000_000_000,
            memory_total_bytes: 16_000_000_000,
            memory_percent: 50.0,
            max_temperature_c: Some(62.0),
        };
        assert!(evaluate_thresholds(normal, thresholds, "2026-12-19T12:00:00Z").is_none());

        let spike = ResourceSample {
            cpu_percent: 96.2,
            memory_used_bytes: 14_500_000_000,
            memory_total_bytes: 16_000_000_000,
            memory_percent: 90.6,
            max_temperature_c: Some(88.0),
        };
        let event = evaluate_thresholds(spike, thresholds, "2026-12-19T12:00:10Z")
            .expect("should emit resource_spike");
        assert_eq!(event.event_type, "resource_spike");
        assert_eq!(event.severity, "error");
        assert!(event.payload_json.contains("CPU 96.2%"));
        assert!(event.payload_json.contains("RAM 90.6%"));
    }
}
