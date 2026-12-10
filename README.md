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
El daemon ejecuta un ciclo periódico ligero al iniciar y cada 5 minutos:
- **Boot (`sysinfo`):** detecta la marca de arranque actual en Windows, macOS y Linux.
- **Batería:** PowerShell/WMI en Windows, `/sys/class/power_supply` en Linux, `pmset` en macOS.
- **Instalaciones y crashes:** adaptadores base preparados para cada SO.

Si un comando nativo no existe o requiere privilegios adicionales, el colector omite el evento sin interrumpir la aplicación.
