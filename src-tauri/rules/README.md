# Reglas de correlación en YAML — Caja Negra

Caja Negra carga reglas declarativas en formato YAML desde dos orígenes:
1. **Reglas embebidas** (`src-tauri/rules/*.yaml`), compiladas en el binario con `include_str!`.
2. **Reglas del usuario** (`%APPDATA%/cajanegra/rules/*.yaml` en Windows o `~/.config/cajanegra/rules/*.yaml` en Linux/macOS). Si una regla de usuario tiene el mismo `id` que una embebida, la reemplaza.

## Esquema mínimo viable

```yaml
id: boot_slowdown_after_install
severity: warn
title: "El arranque se volvió más lento tras una instalación"
description: |
  Detecta si el tiempo de arranque aumentó >= 20% en los 3 días posteriores
  a una instalación de software.
when:
  - type: install
    within_days: 3
  - type: boot
    compare_metric: boot_duration_seconds
    increase_percent: 20
    window_days: 7
evidence: [install, boot]
explanation_template: |
  El {{date}} instalaste {{app_name}}. Desde entonces el arranque pasó de
  {{before_seconds}}s a {{after_seconds}}s ({{increase_percent}}%).
```

## Campos soportados

| Campo | Tipo | Descripción |
| --- | --- | --- |
| `id` | `string` | Identificador único de la regla (`snake_case`). |
| `severity` | `info \| warn \| high` | Severidad del hallazgo (`Finding`). |
| `title` | `string` | Título corto en lenguaje natural. |
| `description` | `string` | Explicación de qué detecta la regla. |
| `when` | `list` | Condiciones de correlación sobre tipos de evento. |
| `evidence` | `list<string>` | Tipos de evento que se adjuntan como evidencia (`evidence_event_ids`). |
| `explanation_template` | `string` | Plantilla con variables `{{clave}}` interpoladas desde los eventos detectados. |

### Condiciones soportadas en `when`
- `type`: tipo de evento (`install`, `boot`, `shutdown`, `crash_boot`, `crash`, `battery`, `resource_spike`).
- `within_days`: ventana en días alrededor del evento ancla (por defecto `3`).
- `window_days`: ventana en días para comparar métrica o contar eventos (por defecto `7`).
- `compare_metric`: campo numérico dentro de `payload_json` a comparar antes y después del evento ancla (ej. `boot_duration_seconds`).
- `increase_percent`: porcentaje mínimo de incremento para disparar el hallazgo.
- `min_count`: cantidad mínima de eventos coincidentes dentro de `window_days` (ej. crashes o picos de recursos).

### Variables comunes de `explanation_template`
- `{{date}}`: fecha (`YYYY-MM-DD`) del evento ancla.
- `{{app_name}}`: nombre de la aplicación (`payload.name` o `payload.app`).
- `{{before_seconds}}` / `{{after_seconds}}` / `{{increase_percent}}`: valores calculados cuando se usa `compare_metric`.
- `{{count}}` / `{{window_days}}`: cantidad de eventos y ventana en días cuando se usa `min_count`.
