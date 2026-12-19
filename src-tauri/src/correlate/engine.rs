use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use serde_json::Value;

use crate::correlate::{loader, CorrelationContext, Rule, RuleCondition, YamlRule};
use crate::db::Database;
use crate::models::{AppResult, Event, EventFilter, Finding};

/// Ejecuta un conjunto de reglas sobre una ventana de eventos y devuelve los hallazgos.
pub fn run_rules(events: &[Event], rules: &[Box<dyn Rule>]) -> Vec<Finding> {
    let ctx = CorrelationContext::new(events);
    let mut findings = Vec::new();
    for rule in rules {
        findings.extend(rule.evaluate(&ctx));
    }
    findings
}

/// Ejecuta la correlación inicial al arrancar la app.
/// No falla ni inserta filas si la base de datos aún está vacía.
pub fn run_startup_correlation(db: &Database) -> AppResult<usize> {
    let events = db.list_events(&EventFilter::default())?;
    if events.is_empty() {
        return Ok(0);
    }
    let rules = loader::load_all_rules();
    let findings = run_rules(&events, &rules);
    db.insert_findings(&findings)
}

impl Rule for YamlRule {
    fn id(&self) -> &str {
        &self.id
    }

    fn evaluate(&self, ctx: &CorrelationContext<'_>) -> Vec<Finding> {
        match self.when.as_slice() {
            [anchor, target] if target.compare_metric.is_some() => {
                evaluate_metric_change(self, anchor, target, ctx.events)
            }
            [anchor, target] => evaluate_anchor_count(self, anchor, target, ctx.events),
            [single] => evaluate_single_cluster(self, single, ctx.events),
            _ => Vec::new(),
        }
    }
}

fn evaluate_metric_change(
    rule: &YamlRule,
    anchor_cond: &RuleCondition,
    target_cond: &RuleCondition,
    events: &[Event],
) -> Vec<Finding> {
    let Some(metric) = target_cond.compare_metric.as_deref() else {
        return Vec::new();
    };
    let min_increase = target_cond.increase_percent.unwrap_or(20.0);
    let within_days = anchor_cond.within_days.unwrap_or(3);
    let window_days = target_cond.window_days.unwrap_or(7);

    let mut findings = Vec::new();

    for anchor in events.iter().filter(|e| e.event_type == anchor_cond.event_type) {
        let Some(anchor_ts) = parse_ts(&anchor.timestamp) else {
            continue;
        };
        let before_start = anchor_ts - Duration::days(window_days);
        let after_end = anchor_ts + Duration::days(within_days);

        let mut before_vals = Vec::new();
        let mut after_vals = Vec::new();
        let mut evidence_ids = Vec::new();
        if let Some(id) = anchor.id {
            evidence_ids.push(id);
        }

        for ev in events.iter().filter(|e| e.event_type == target_cond.event_type) {
            let Some(ts) = parse_ts(&ev.timestamp) else {
                continue;
            };
            let Some(val) = extract_numeric_field(&ev.payload_json, metric) else {
                continue;
            };

            if ts >= before_start && ts < anchor_ts {
                before_vals.push(val);
                if let Some(id) = ev.id {
                    evidence_ids.push(id);
                }
            } else if ts >= anchor_ts && ts <= after_end {
                after_vals.push(val);
                if let Some(id) = ev.id {
                    evidence_ids.push(id);
                }
            }
        }

        if before_vals.is_empty() || after_vals.is_empty() {
            continue;
        }

        let before_avg = mean(&before_vals);
        let after_avg = mean(&after_vals);
        if before_avg <= 0.0 {
            continue;
        }

        let increase = ((after_avg - before_avg) / before_avg) * 100.0;
        if increase < min_increase {
            continue;
        }

        evidence_ids.sort_unstable();
        evidence_ids.dedup();

        let mut vars = HashMap::new();
        vars.insert("date", anchor_ts.format("%Y-%m-%d").to_string());
        vars.insert("app_name", extract_app_name(&anchor.payload_json));
        vars.insert("before_seconds", format!("{before_avg:.1}"));
        vars.insert("after_seconds", format!("{after_avg:.1}"));
        vars.insert("increase_percent", format!("{increase:.0}"));

        findings.push(Finding {
            id: None,
            rule_id: rule.id.clone(),
            severity: normalize_severity(&rule.severity),
            title: rule.title.clone(),
            explanation: render_template(&rule.explanation_template, &vars),
            evidence_event_ids: evidence_ids,
            window_start: before_start.to_rfc3339(),
            window_end: after_end.to_rfc3339(),
        });
    }

    findings
}

fn evaluate_anchor_count(
    rule: &YamlRule,
    anchor_cond: &RuleCondition,
    target_cond: &RuleCondition,
    events: &[Event],
) -> Vec<Finding> {
    let min_count = target_cond.min_count.unwrap_or(1);
    let window_days = target_cond
        .window_days
        .or(anchor_cond.within_days)
        .unwrap_or(2);

    let mut findings = Vec::new();

    for anchor in events.iter().filter(|e| e.event_type == anchor_cond.event_type) {
        let Some(anchor_ts) = parse_ts(&anchor.timestamp) else {
            continue;
        };
        let window_end = anchor_ts + Duration::days(window_days);

        let mut matching = Vec::new();
        for ev in events.iter().filter(|e| e.event_type == target_cond.event_type) {
            if let Some(ts) = parse_ts(&ev.timestamp) {
                if ts >= anchor_ts && ts <= window_end {
                    matching.push(ev);
                }
            }
        }

        if matching.len() < min_count {
            continue;
        }

        let mut evidence_ids = Vec::new();
        if let Some(id) = anchor.id {
            evidence_ids.push(id);
        }
        for ev in &matching {
            if let Some(id) = ev.id {
                evidence_ids.push(id);
            }
        }
        evidence_ids.sort_unstable();
        evidence_ids.dedup();

        let mut vars = HashMap::new();
        vars.insert("date", anchor_ts.format("%Y-%m-%d").to_string());
        vars.insert("app_name", extract_app_name(&anchor.payload_json));
        vars.insert("count", matching.len().to_string());
        vars.insert("window_days", window_days.to_string());

        findings.push(Finding {
            id: None,
            rule_id: rule.id.clone(),
            severity: normalize_severity(&rule.severity),
            title: rule.title.clone(),
            explanation: render_template(&rule.explanation_template, &vars),
            evidence_event_ids: evidence_ids,
            window_start: anchor_ts.to_rfc3339(),
            window_end: window_end.to_rfc3339(),
        });
    }

    findings
}

fn evaluate_single_cluster(
    rule: &YamlRule,
    cond: &RuleCondition,
    events: &[Event],
) -> Vec<Finding> {
    let min_count = cond.min_count.unwrap_or(3);
    let window_days = cond.window_days.unwrap_or(1);

    let mut matched: Vec<(&Event, DateTime<Utc>)> = events
        .iter()
        .filter(|e| e.event_type == cond.event_type)
        .filter_map(|e| parse_ts(&e.timestamp).map(|ts| (e, ts)))
        .collect();

    if matched.len() < min_count {
        return Vec::new();
    }

    matched.sort_by_key(|(_, ts)| *ts);
    let window_end = matched.last().map(|(_, ts)| *ts).unwrap();
    let window_start = window_end - Duration::days(window_days);

    let in_window: Vec<(&Event, DateTime<Utc>)> = matched
        .into_iter()
        .filter(|(_, ts)| *ts >= window_start && *ts <= window_end)
        .collect();

    if in_window.len() < min_count {
        return Vec::new();
    }

    let mut evidence_ids: Vec<i64> = in_window.iter().filter_map(|(ev, _)| ev.id).collect();
    evidence_ids.sort_unstable();
    evidence_ids.dedup();

    let mut vars = HashMap::new();
    vars.insert("count", in_window.len().to_string());
    vars.insert("window_days", window_days.to_string());
    vars.insert("date", window_end.format("%Y-%m-%d").to_string());

    vec![Finding {
        id: None,
        rule_id: rule.id.clone(),
        severity: normalize_severity(&rule.severity),
        title: rule.title.clone(),
        explanation: render_template(&rule.explanation_template, &vars),
        evidence_event_ids: evidence_ids,
        window_start: window_start.to_rfc3339(),
        window_end: window_end.to_rfc3339(),
    }]
}

fn render_template(template: &str, vars: &HashMap<&str, String>) -> String {
    let mut rendered = template.trim().replace('\n', " ");
    for (key, value) in vars {
        let token = format!("{{{{{key}}}}}");
        rendered = rendered.replace(&token, value);
    }
    rendered
}

fn parse_ts(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

fn extract_numeric_field(payload_json: &str, field: &str) -> Option<f64> {
    let parsed: Value = serde_json::from_str(payload_json).ok()?;
    parsed.get(field)?.as_f64()
}

fn extract_app_name(payload_json: &str) -> String {
    let Ok(parsed) = serde_json::from_str::<Value>(payload_json) else {
        return "una aplicación".into();
    };
    parsed
        .get("name")
        .or_else(|| parsed.get("app"))
        .or_else(|| parsed.get("summary"))
        .and_then(Value::as_str)
        .unwrap_or("una aplicación")
        .to_string()
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn normalize_severity(raw: &str) -> String {
    match raw.trim().to_lowercase().as_str() {
        "high" | "critical" | "error" => "high".into(),
        "warn" | "warning" => "warn".into(),
        _ => "info".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::correlate::loader::load_embedded_rules;
    use crate::db::Database;

    #[test]
    fn detects_boot_slowdown_after_install_and_persists_finding() {
        let rules: Vec<Box<dyn Rule>> = load_embedded_rules()
            .expect("load rules")
            .into_iter()
            .map(|r| Box::new(r) as Box<dyn Rule>)
            .collect();

        let mut e1 = Event::new("2026-12-10T08:00:00Z", "boot", "info", r#"{"boot_duration_seconds":20}"#, "sysinfo");
        e1.id = Some(1);
        let mut e2 = Event::new("2026-12-12T10:00:00Z", "install", "info", r#"{"name":"HeavySuite 4.0"}"#, "windows_registry");
        e2.id = Some(2);
        let mut e3 = Event::new("2026-12-13T08:00:00Z", "boot", "info", r#"{"boot_duration_seconds":30}"#, "sysinfo");
        e3.id = Some(3);

        let findings = run_rules(&[e1, e2, e3], &rules);
        let slowdown = findings
            .iter()
            .find(|f| f.rule_id == "boot_slowdown_after_install")
            .expect("should detect boot slowdown");

        assert_eq!(slowdown.severity, "warn");
        assert!(slowdown.explanation.contains("HeavySuite 4.0"));
        assert!(slowdown.explanation.contains("20.0s"));
        assert!(slowdown.explanation.contains("30.0s"));
        assert!(slowdown.explanation.contains("50%"));
        assert_eq!(slowdown.evidence_event_ids, vec![1, 2, 3]);

        let db = Database::open_in_memory().expect("open db");
        assert_eq!(db.insert_findings(&findings).expect("insert findings"), 1);
        // Re-inserción idempotente debe ignorarse.
        assert_eq!(db.insert_findings(&findings).expect("insert duplicate"), 0);

        let stored = db
            .list_findings(Some("boot_slowdown_after_install"), None)
            .expect("list findings");
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].evidence_event_ids, vec![1, 2, 3]);
    }

    #[test]
    fn detects_crashes_after_install_and_resource_spike_cluster() {
        let rules: Vec<Box<dyn Rule>> = load_embedded_rules()
            .expect("load rules")
            .into_iter()
            .map(|r| Box::new(r) as Box<dyn Rule>)
            .collect();

        let events = vec![
            Event { id: Some(10), ..Event::new("2026-12-15T09:00:00Z", "install", "info", r#"{"name":"BadDriver"}"#, "windows_registry") },
            Event { id: Some(11), ..Event::new("2026-12-15T12:00:00Z", "crash", "error", r#"{"app":"editor.exe"}"#, "windows_event_log") },
            Event { id: Some(12), ..Event::new("2026-12-16T08:00:00Z", "crash", "error", r#"{"app":"editor.exe"}"#, "windows_event_log") },
            Event { id: Some(20), ..Event::new("2026-12-18T10:00:00Z", "resource_spike", "warning", r#"{"cpu_percent":92}"#, "sysinfo") },
            Event { id: Some(21), ..Event::new("2026-12-18T11:00:00Z", "resource_spike", "warning", r#"{"cpu_percent":94}"#, "sysinfo") },
            Event { id: Some(22), ..Event::new("2026-12-18T12:00:00Z", "resource_spike", "error", r#"{"cpu_percent":97}"#, "sysinfo") },
        ];

        let findings = run_rules(&events, &rules);
        let ids: Vec<&str> = findings.iter().map(|f| f.rule_id.as_str()).collect();
        assert!(ids.contains(&"crashes_after_install"));
        assert!(ids.contains(&"resource_spikes_cluster"));
    }

    #[test]
    fn startup_correlation_succeeds_on_empty_db() {
        let db = Database::open_in_memory().expect("open empty in-memory db");
        let inserted = run_startup_correlation(&db).expect("startup correlation should succeed");
        assert_eq!(inserted, 0);
        assert!(db.list_findings(None, None).expect("list findings").is_empty());
    }
}
