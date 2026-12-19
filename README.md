# Caja Negra (MVP)

[![Release Windows](https://github.com/6Edgar9/caja-negra/actions/workflows/release.yml/badge.svg)](https://github.com/6Edgar9/caja-negra/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.1.0-indigo.svg)](CHANGELOG.md)

Aplicación de escritorio **local-first** (Tauri 2 + Rust + SQLite) que registra una línea de tiempo de eventos básicos de una laptop (arranques, batería, instalaciones y crashes) y permite exportarlos como informe en Markdown.

> **100% offline:** sin dependencias de red, sin telemetría y sin sincronización externa.

## Instalación

### Opción A: Descargar instalador (Windows)
1. Cuando se publique un release, descarga el archivo `.msi` o `-setup.exe` (NSIS) desde la página de [GitHub Releases](https://github.com/6Edgar9/caja-negra/releases).
2. El instalador NSIS instala en modo **usuario actual (`currentUser`)**, por lo que no requiere permisos de administrador.

> **Aviso sobre Windows SmartScreen:** En la versión `0.1.0` los instaladores aún **no tienen firma de código** (code signing). Es normal que Windows muestre una advertencia de SmartScreen al abrirlos; puedes continuar con *«Más información» → «Ejecutar de todas formas»* o compilar directamente desde el código fuente.

### Opción B: Compilar desde fuente
```bash
git clone https://github.com/6Edgar9/caja-negra.git
cd caja-negra
npm install
npm run tauri build
```
Los instaladores generados aparecerán en:
- `src-tauri/target/release/bundle/msi/` (`.msi`)
- `src-tauri/target/release/bundle/nsis/` (`.exe`)

## Primeros pasos
1. La primera vez que abres **Caja Negra**, se crea una base de datos SQLite local vacía en `%APPDATA%\com.cajanegra.app\caja_negra.sqlite3` (en Windows).
2. Deja la app abierta unos minutos o pulsa **Capturar ahora** para ejecutar la primera lectura de instalaciones, arranques, crashes y batería.
3. Usa tu laptop con normalidad: el muestreo de recursos corre cada 10 s y los eventos de sistema cada 60 s.
4. Al abrir la app se ejecuta una pasada automática de correlación con los eventos guardados; también puedes pulsar **Recalcular** en el panel de **Hallazgos** para volver a evaluar las reglas YAML.

## Limitaciones actuales (v0.1.0)
- **Solo captura mientras la app está abierta:** en `v0.1.0` no hay inicio automático (*autostart*) ni icono en la bandeja del sistema (*tray*). Ambos están previstos para `v0.2.0`.
- **Correlación al abrir y bajo demanda:** al iniciar la app se ejecuta automáticamente una pasada de correlación en un hilo separado y los hallazgos se refrescan al finalizar. También puedes pulsar **Recalcular** cuando quieras.
- **Métricas de arranque en Windows:** la regla `boot_slowdown_after_install` requiere `boot_duration_seconds`, dato que aún no se captura en `v0.1.0` (solo se registran eventos `6005`/`6006`/`6008`/`41`).
- **Temperatura *best-effort*:** en algunas laptops Windows no expone sensores vía `sysinfo`; los picos de CPU/RAM se siguen registrando aunque la temperatura no esté disponible.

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
        └── lib.rs             # Inicialización y bucles de captura mientras la app está abierta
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
