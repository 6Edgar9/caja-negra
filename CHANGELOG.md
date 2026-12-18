# Changelog

Todos los cambios notables de **Caja Negra** se documentan en este archivo.
El formato se basa en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/)
y el proyecto sigue [Versionado Semántico](https://semver.org/lang/es/).

## [0.1.0] - 2026-12-19

### Añadido
- **Línea de tiempo local-first (100% offline):** registra y muestra en tu propio equipo el historial de tu laptop sin enviar datos a internet ni usar telemetría.
- **Captura real en Windows:** detecta programas instalados (Registro de Windows), arranques/apagados/reinicios inesperados (Event Log `System`), fallos de aplicaciones (`Application`) y estado de batería.
- **Detección de picos de recursos:** monitorea CPU, RAM y temperatura (cuando el equipo la expone) cada 10 segundos y guarda únicamente los picos que superan el umbral para mantener la base de datos ligera.
- **Hallazgos explicados en lenguaje claro:** analiza tu historial usando reglas declarativas en YAML (incluyendo reglas propias del usuario en `%APPDATA%\cajanegra\rules\`) y explica qué ocurrió sin tecnicismos innecesarios.
- **Panel visual de hallazgos:** muestra tarjetas ordenadas por severidad (`High`, `Warn`, `Info`), permite recalcular bajo demanda y resalta automáticamente en la línea de tiempo los eventos que respaldan cada hallazgo.
- **Filtros e informe exportable:** filtra eventos por tipo y rango de fechas y exporta un informe legible en formato Markdown (`.md`).
- **Instaladores para Windows:** empaquetado listo en formatos `.msi` y `.exe` (NSIS, instalación por usuario sin requerir permisos de administrador).
