use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::correlate::{Rule, YamlRule};
use crate::models::{AppError, AppResult};

const EMBEDDED_RULES: &[(&str, &str)] = &[
    (
        "boot_slowdown_after_install.yaml",
        include_str!("../../rules/boot_slowdown_after_install.yaml"),
    ),
    (
        "crashes_after_install.yaml",
        include_str!("../../rules/crashes_after_install.yaml"),
    ),
    (
        "resource_spikes_cluster.yaml",
        include_str!("../../rules/resource_spikes_cluster.yaml"),
    ),
];

/// Ruta de reglas de usuario: `%APPDATA%/cajanegra/rules/` en Windows o equivalente XDG.
pub fn user_rules_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|base| PathBuf::from(base).join("cajanegra").join("rules"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            return Some(PathBuf::from(xdg).join("cajanegra").join("rules"));
        }
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config").join("cajanegra").join("rules"))
    }
}

/// Parsea una regla YAML individual desde texto.
pub fn parse_rule_yaml(source_name: &str, content: &str) -> AppResult<YamlRule> {
    let rule: YamlRule = serde_yaml::from_str(content).map_err(|err| AppError::Collector {
        collector: format!("correlate:{source_name}"),
        message: err.to_string(),
    })?;
    Ok(rule)
}

/// Carga únicamente las reglas embebidas con `include_str!`.
pub fn load_embedded_rules() -> AppResult<Vec<YamlRule>> {
    let mut rules = Vec::new();
    for (name, content) in EMBEDDED_RULES {
        rules.push(parse_rule_yaml(name, content)?);
    }
    Ok(rules)
}

/// Carga reglas YAML de una carpeta externa (si existe), ignorando archivos no YAML.
pub fn load_rules_from_dir(dir: &Path) -> Vec<YamlRule> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut rules = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let is_yaml = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("yaml") || ext.eq_ignore_ascii_case("yml"));
        if !is_yaml {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        let label = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("user_rule.yaml");
        if let Ok(rule) = parse_rule_yaml(label, &content) {
            rules.push(rule);
        }
    }
    rules
}

/// Combina reglas embebidas + reglas de usuario (las de usuario sobrescriben por `id`).
pub fn load_all_rules() -> Vec<Box<dyn Rule>> {
    let mut by_id: BTreeMap<String, YamlRule> = BTreeMap::new();

    if let Ok(embedded) = load_embedded_rules() {
        for rule in embedded {
            by_id.insert(rule.id.clone(), rule);
        }
    }

    if let Some(dir) = user_rules_dir() {
        for rule in load_rules_from_dir(&dir) {
            by_id.insert(rule.id.clone(), rule);
        }
    }

    by_id
        .into_values()
        .map(|rule| Box::new(rule) as Box<dyn Rule>)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_embedded_yaml_rules() {
        let rules = load_embedded_rules().expect("load embedded yaml rules");
        assert!(rules.len() >= 3);
        let ids: Vec<&str> = rules.iter().map(|r| r.id.as_str()).collect();
        assert!(ids.contains(&"boot_slowdown_after_install"));
        assert!(ids.contains(&"crashes_after_install"));
        assert!(ids.contains(&"resource_spikes_cluster"));
    }
}
