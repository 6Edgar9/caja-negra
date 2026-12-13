pub mod engine;
pub mod loader;

use serde::Deserialize;

use crate::models::{Event, Finding};

/// Contexto entregado a cada regla durante una corrida de correlación.
pub struct CorrelationContext<'a> {
    pub events: &'a [Event],
}

impl<'a> CorrelationContext<'a> {
    pub fn new(events: &'a [Event]) -> Self {
        Self { events }
    }
}

/// Trait común para reglas de correlación (YAML o nativas en Rust).
pub trait Rule: Send + Sync {
    fn id(&self) -> &str;
    fn evaluate(&self, ctx: &CorrelationContext<'_>) -> Vec<Finding>;
}

/// Definición declarativa cargada desde archivos `*.yaml`.
#[derive(Debug, Clone, Deserialize)]
pub struct YamlRule {
    pub id: String,
    pub severity: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub when: Vec<RuleCondition>,
    #[serde(default)]
    pub evidence: Vec<String>,
    pub explanation_template: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RuleCondition {
    #[serde(rename = "type")]
    pub event_type: String,
    pub within_days: Option<i64>,
    pub window_days: Option<i64>,
    pub compare_metric: Option<String>,
    pub increase_percent: Option<f64>,
    pub min_count: Option<usize>,
}
