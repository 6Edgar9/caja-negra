# AGENTS.md — Caja Negra

Reglas del repositorio para agentes de desarrollo y colaboradores.

## Principio rector
- **Local-first y sin red:** Caja Negra funciona 100% offline. Todos los eventos capturados se almacenan únicamente en SQLite dentro del dispositivo del usuario.
- No se implementan autenticación, cifrado ni sincronización en el MVP.

## Dependencias prohibidas
- **Electron** (Tauri 2 es obligatorio).
- Cualquier librería de **red o cliente HTTP** (p. ej. `reqwest`, `ureq`, `hyper`, `axios`, `socket.io`).
- Cualquier librería de **telemetría, analítica o crash reporting externo** (p. ej. Sentry, PostHog, Mixpanel, OpenTelemetry exporters).

## Convención de nombres para colectores y adaptadores por SO
Los colectores viven en `src-tauri/src/collectors/` y siguen estas reglas:
- **Un archivo por tipo de evento**, en `snake_case`: `boot.rs`, `battery.rs`, `installs.rs`, `crashes.rs`, `resources.rs`.
- Cada módulo implementa el trait `EventCollector` definido en `src-tauri/src/collectors/mod.rs` (`fn name(&self) -> &'static str` y `fn poll(&self) -> AppResult<Vec<Event>>`).
- **Adaptadores por SO:** viven en subcarpetas por plataforma (`src-tauri/src/collectors/windows/`, futuro `linux/` y `macos/`), manteniendo un archivo por tipo de evento (`installs.rs`, `boot.rs`, `crashes.rs`).
  - Las llamadas al SO deben ir bajo `#[cfg(target_os = "...")]`.
  - Toda plataforma sin adaptador implementado aún debe tener un stub `#[cfg(not(target_os = "..."))]` que devuelva `Ok(vec![])` para no romper compilación cruzada.
  - Exponer una función pura de parseo (`parse_*_json`) en cada adaptador para poder testear el mapeo e inserción en SQLite sin invocar comandos del SO.
- Si un comando del SO no está disponible o falla por permisos, el colector devuelve un `Ok(vec![])` o `Result::Err` manejado sin tumbar el daemon.
- El campo `type` en SQLite usa singular en minúsculas (`install`, `crash`, `boot`, `shutdown`, `crash_boot`, `battery`, `resource_spike`) y `source` identifica el origen (`sysinfo`, `windows_registry`, `windows_event_log`, `windows_wmi`, `journald`, `unified_log`, etc.).

## Comandos de desarrollo, test y build

### Frontend
```bash
npm install
npm run dev          # Servidor Vite de desarrollo
npm run build        # Verificación de tipos (tsc) + build de producción
npm test             # Tests de frontend (Vitest)
```

### Backend (Rust)
```bash
cd src-tauri
cargo test           # Tests unitarios (SQLite, reporte Markdown, etc.)
cargo check          # Verificación rápida de compilación
```

### App de escritorio (Tauri 2)
```bash
npm run tauri dev    # Arranca frontend + backend Tauri en modo desarrollo
npm run tauri build  # Compila el ejecutable/instalador nativo
```
*(Requiere `@tauri-apps/cli` instalado local o globalmente con `npm install -g @tauri-apps/cli`.)*

## Deuda técnica conocida (no "arreglar" sin discusión)

### Polling vs event-driven
Los colectores `boot`, `installs` y `crashes` en Windows hacen polling cada 60 s. No es event-driven real. Es aceptable para el MVP porque:
- `installs` son raros y el polling no pierde eventos,
- `crashes` consecutivos de la misma app sí pueden perderse si el log rota entre polls. Documentado, no bloqueante.

No migrar a WMI subscriptions / ETW sin un benchmark que demuestre que el polling actual pierde eventos en uso real.

### Cooldown de `resource_spike`
`resources.rs` emite un evento cada vez que un umbral se supera. Si la CPU está al 95% durante 5 min, salen ~30 eventos seguidos. **Falta un cooldown de ~2 min por tipo de spike.** No es un bug, es ruido conocido; se corrige en la iteración de pulido de UX, no antes de tener UI de hallazgos.

### Temperatura en Windows
`sysinfo` devuelve `None` o valores fijos en muchas laptops porque el driver WMI no expone sensores. El umbral de 85 °C puede no dispararse nunca. La temperatura es **best-effort**: si es `None` pero CPU/RAM superan umbral, el evento se emite igualmente. No intentar leer sensores con WMI raw ni crates externos sin justificarlo.

### Frontend sin estado global
`App.tsx` maneja estado local. Si la UI de hallazgos crece, evaluar Zustand o Context antes de meter prop drilling. No introducir Redux.

### Sin red, sin telemetría, sin LLM
Restricción dura del proyecto. Cualquier PR que añada una dependencia de red debe justificarse explícitamente en el PR.

### Regla `boot_slowdown_after_install` sin datos
`windows/boot.rs` emite `event_id`, `provider` y `summary` pero **no** `boot_duration_seconds`.
La regla `boot_slowdown_after_install` no puede dispararse con eventos reales hasta que se capture la duración del arranque (candidato: EventID 100 de `Diagnostics-Performance`).
No borrar la regla; es el caso de uso de referencia para cuando llegue el colector.
