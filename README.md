# Caja Negra (MVP)

Aplicación de escritorio **local-first** (Tauri 2 + Rust + SQLite) que registra una línea de tiempo de eventos básicos de una laptop (arranques, batería, instalaciones y crashes) y permite exportarlos como informe en Markdown.

> **100% offline:** sin dependencias de red, sin telemetría y sin sincronización externa.

## Stack
- **Shell de escritorio:** Tauri 2
- **Backend:** Rust, `rusqlite` (SQLite bundled), `sysinfo`, `chrono`
- **Frontend:** React 19, TypeScript, Tailwind CSS v4, Vite
- **Tests:** `cargo test` (Rust) + Vitest / React Testing Library (Frontend)

## Estructura del proyecto
```text
caja-negra/
├── AGENTS.md                  # Reglas y convenciones para desarrollo
├── src/                       # UI de línea de tiempo (React + TypeScript)
│   ├── components/            # FilterBar, Timeline, ReportPreview y tests
│   ├── services/tauri.ts      # Wrapper tipado sobre invoke()
│   └── types/events.ts        # Tipos compartidos con el backend
└── src-tauri/                 # Backend Rust + Tauri 2
    └── src/
        ├── collectors/        # boot, battery, installs, crashes (adaptadores por SO)
        ├── db/                # Esquema SQLite (`events`), migraciones y CRUD
        ├── report/            # Generación de informe Markdown
        ├── commands.rs        # Comandos IPC expuestos al frontend
        ├── models.rs          # Estructuras de datos compartidas
        └── lib.rs             # Inicialización y daemon ligero en segundo plano
```

## Requisitos previos
- **Rust** (`rustup`, toolchain estable)
- **Node.js** 18+ y `npm`
- **Tauri CLI**: `npm install -g @tauri-apps/cli` (o usar el devDependency local)
- Dependencias nativas de Tauri 2 según tu SO:
  - **Windows:** WebView2 Runtime y Microsoft C++ Build Tools.
  - **macOS:** Xcode Command Line Tools (`xcode-select --install`).
  - **Linux (Debian/Ubuntu):** `libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`.

## Compilación y ejecución

1. Instalar dependencias de frontend:
   ```bash
   npm install
   ```

2. Ejecutar tests unitarios:
   ```bash
   # Backend Rust (SQLite + reporte Markdown)
   cargo test --manifest-path src-tauri/Cargo.toml

   # Frontend (renderizado de Timeline con mocks)
   npm test
   ```

3. Arrancar la aplicación en modo desarrollo:
   ```bash
   npm run tauri dev
   ```

4. Compilar para producción:
   ```bash
   npm run build
   npm run tauri build
   ```

## Notas sobre colectores por SO
El daemon ejecuta dos bucles ligeros independientes:
- **Eventos del sistema (cada 60 s):** `installs`, `boot`, `crashes` y `battery`.
- **Recursos (cada 10 s):** CPU %, RAM usada y temperatura máxima vía `sysinfo`. Solo guarda eventos `resource_spike` cuando se supera el umbral configurable (85% CPU, 85% RAM o 85 °C por defecto).

En macOS y Linux los adaptadores de `installs`, `boot` y `crashes` mantienen stubs seguros (`Ok(vec![])`) mientras se implementan sus adaptadores nativos.

## Eventos capturados en Windows

| Tipo (`type`) | Severidad | Origen (`source`) | Fuente real en Windows | Campos principales del `payload_json` |
| --- | --- | --- | --- | --- |
| `install` | `info` | `windows_registry` | `HKLM\...\Uninstall` (64/32 bits) y `HKCU\...\Uninstall` | `name`, `version`, `install_date`, `publisher` (deduplicado por `(name, version)`) |
| `boot` | `info` | `windows_event_log` | `System` EventID `6005` (EventLog iniciado) | `event_id`, `provider`, `summary` |
| `shutdown` | `info` | `windows_event_log` | `System` EventID `6006` (apagado limpio) | `event_id`, `provider`, `summary` |
| `crash_boot` | `error` / `critical` | `windows_event_log` | `System` EventID `6008` (cierre inesperado) y `41` (Kernel-Power) | `event_id`, `provider`, `summary` |
| `crash` | `error` / `warning` | `windows_event_log` | `Application` EventID `1000` (Application Error) y `1001` (WER) | `event_id`, `provider`, `app`, `module`, `message` |
| `battery` | `info` / `warning` | `windows_wmi` | `Win32_Battery` vía PowerShell | `percent`, `status_code`, `state` |
| `resource_spike` | `warning` / `error` | `sysinfo` | Muestreo cada 10 s con `sysinfo` (solo si supera umbral) | `cpu_percent`, `memory_percent`, `memory_used_gb`, `memory_total_gb`, `max_temperature_c`, `triggers` |

## Hallazgos
La vista principal muestra un layout de dos columnas en escritorio (**Hallazgos** a la izquierda y **Línea de tiempo** a la derecha; apilado en móvil):
- Las tarjetas de hallazgos se ordenan por severidad (`High` → `Warn` → `Info`) y luego por fecha descendente (`window_end`).
- Pulsa **Recalcular** para ejecutar las reglas YAML de correlación (`src-tauri/rules/` + reglas del usuario) y refrescar la lista.
- **Flujo clic en tarjeta → resalta eventos:** al hacer clic (o presionar `Enter`) en un hallazgo, la línea de tiempo resalta con borde ámbar sus eventos de evidencia y hace scroll automático al primero. Haz clic en el fondo de la timeline o pulsa `Escape` para limpiar la selección.
