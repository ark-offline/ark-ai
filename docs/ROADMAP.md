# Hoja de Ruta (`ROADMAP`) — `ark-ai`

Esta hoja de ruta registra los hitos completados desde `v1.0.0` hasta `v1.5.0`, manteniendo siempre las garantías innegociables de **0 % red en runtime**, **cero instalación** y **operación sobre medios de solo lectura**.

---

## `v1.0.0` — Núcleo Portable Estable *(Completado)*

- [x] Workspace Rust (`edition = "2024"`, `resolver = "2"`), gobernanza `00-offline-strict` y auditoría de producción (0 `.unwrap()`/`panic!` fuera de tests).
- [x] **`core/hw-probe`** y **`core/tier-selector`**: Autodetección offline de CPU/SIMD/RAM/Vulkan/NVIDIA y selección determinista con protección anti-OOM.
- [x] **`core/rag-engine`**: Índice unificado `knowledge.sqlite` (`SCHEMA_VERSION = 1`) con SQLite + FTS5 `bundled`, soporte `SQLITE_OPEN_READ_ONLY`, deduplicación `SHA-256` y extracción PDF multipágina (`lopdf`).
- [x] **`packages/launcher`** y **`packages/usb-builder`**: Consola web dual 100 % offline (búsqueda FTS5 sin IA en `~1.14 ms` + chat RAG con citas `[Archivo.pdf - pág. X]`), empaquetador USB con `CHECKSUMS.sha256` y pipeline automático de releases multiplataforma.

---

## `v1.1.0` — Arsenal Multi-Modelo, Streaming y Telemetría *(Completado)*

**Objetivo:** Soportar múltiples modelos cuantizados y abliterados en una misma unidad USB con evaluación automática de hardware, cambio en caliente y telemetría en tiempo real.

- [x] Catálogo multi-modelo abliterado (`catalog.toml` + autodescubrimiento de `*.gguf` en `/models/`).
- [x] Evaluación dinámica de compatibilidad por hardware (`Optimal`, `Partial`, `Incompatible`) recalculando capas GPU (`-ngl`), hilos (`-t`) y contexto (`-c`).
- [x] Hot-swap de motor `llama-server` en caliente (`GET /api/models` y `POST /api/engine/switch`) sin reiniciar `launcher`.
- [x] Perfiles de prompt seleccionables: *Supervivencia / RAG Estricto* (`strict_rag`) y *Asistente Libre / Técnico* (`free_technical`).
- [x] Streaming de tokens mediante Server-Sent Events (SSE) + botón **Detener** generación en vivo.
- [x] Widget de telemetría local en tiempo real (`tokens/s`, `TTFT ms` y RAM libre/total vía `GET /api/telemetry`).
- [x] Soporte de `catalog.toml` (`catalog_path`) y empaquetado multi-modelo validado por `SHA-256` en `packages/usb-builder`.

---

## `v1.2.0` — Estación de Campo Colaborativa (LAN) y Visor Documental *(Completado)*

**Objetivo:** Permitir que un único equipo anfitrión comparta de forma segura la estación offline con teléfonos/tablets en una red local aislada (sin Internet) y agilizar la inspección visual de manuales.

- [x] **Modo Servidor LAN:** Flags `--lan`, `--pin <codigo>` y `--no-auth`, generación 100 % offline de código QR en SVG para conexión rápida desde móviles, control de concurrencia de inferencia con `tokio::sync::Semaphore`, interfaz *mobile-first* y scripts plug-and-play LAN.
- [x] **Citas PDF Clickeables:** Endpoint seguro de solo lectura `GET /api/docs/{*path}` para abrir directamente el PDF citado en la página exacta (`#page=X`).
- [x] **Productividad en Campo:** Historial de sesiones persistente en almacenamiento local del navegador, exportación de consultas/respuestas verificadas a Markdown (`.md`) y chips de consultas rápidas de emergencia.

---

## `v1.3.0` — Aceleración Heterogénea y Búsqueda Híbrida *(Completado)*

**Objetivo:** Expandir la detección nativa de aceleradores gráficos no-NVIDIA, incorporar recuperación semántica vectorial y sumar enciclopedias ZIM.

- [x] **Detección GPU AMD e Intel (`core/hw-probe` y `core/tier-selector`):** Consulta nativa de VRAM dedicada/compartida vía DXGI en Windows y `/sys/class/drm` (`sysfs`) en Linux, con escalado anti-OOM en Vulkan.
- [x] **Búsqueda Híbrida (`SCHEMA_VERSION = 2`):** Fusión de ranking léxico (`FTS5` BM25) y similitud coseno sobre vectores locales de `256` dimensiones (`Reciprocal Rank Fusion`) con migración automática `v1 -> v2` y retrocompatibilidad `open_read_only` con bases `v1`.
- [x] **Integración Opcional de Kiwix (`plugins/kiwix` y `packages/launcher`):** Supervisión portable de `kiwix-serve` (`127.0.0.1:8082`) y proxy inverso `/api/kiwix/{*path}` para lectura offline de archivos `.zim` (Wikipedia médica, Wikibooks, cartografía básica).

---

## `v1.4.0` — Multi-Engine, Visión Multimodal, Personas y API OpenAI *(Completado)*

**Objetivo:** Desacoplar el launcher de un único motor de inferencia, permitir motores alternativos portables (`strata`) por modelo, habilitar visión multimodal (`mmproj`), sumar personas tácticas offline, exponer una API local compatible con OpenAI e incorporar empaquetado opt-in aislado para plugins externos sin romper las garantías offline.

- [x] **Catálogo Multi-Engine (`core/tier-selector`):** Campos opcionales `engine` (`"llama-cpp"` por defecto, `"strata"`) y `mmproj` (proyector multimodal) en `catalog.toml`, con `parse_catalog_toml` público y exclusión de `mmproj-*.gguf` en el autodescubrimiento.
- [x] **Resolución portable de motores (`packages/launcher/src/paths.rs`):** `engines/<engine>/<engine>[.exe]` con retrocompatibilidad total para `engines/<backend>/llama-server[.exe]`, `engines/llama-cpp/` y `engines/llama-server[.exe]`, y rechazo de identificadores con *path traversal*.
- [x] **Supervisor multi-motor y Visión `mmproj` (`packages/launcher/src/engine.rs`):** Hot-swap entre `llama-cpp` y `strata` siempre ligado a `127.0.0.1:8081`, validación anti-*path traversal* de `mmproj` dentro de `models/` (degradando con warning a solo texto si falta el proyector) y soporte de `image_data_url` (límite ~5 MiB) en `/api/chat` y `/api/chat/stream`.
- [x] **API local OpenAI-compatible y Streaming sin timeout de cuerpo:** `GET /v1/models` y `POST /v1/chat/completions` (proxy transparente JSON/SSE hacia el motor activo, protegido por PIN en `--lan`, serializado por `Semaphore`, `503` limpio sin motor y cliente HTTP de streaming con `connect_timeout` de `15 s` sin límite total de cuerpo de `120 s`).
- [x] **Selector de Personas y UI multimodal (`packages/launcher`):** 4 perfiles tácticos (`strict_rag`, `code_engineer`, `field_medical`, `free_technical`), adjunto de imágenes 100 % client-side (`FileReader.readAsDataURL`) y badge de motor / aviso de binario faltante en el selector web.
- [x] **Catálogo maestro (`docs/catalog.master.toml`):** Modelos organizados por tier y tamaño de USB (16/32/64/128 GB), incluyendo `Qwen 3.8 Flash Next SC117` sobre `strata` y `Qwen3-VL 8B` con `mmproj`.
- [x] **Empaquetado `strata`, Tor opt-in aislado y Android APKs (`packages/usb-builder`):** Soporte SHA-256 verificado para `engines/strata/`, `plugins/tor/` (con scripts separados que advierten requerir red fuera del núcleo `ark-ai`) y `apps/android/` (`PrivateLM.apk` u otros `.apk` para sideloading offline).

---

## `v1.5.0` — RAG Efímero en RAM, Mapas Offline `.pmtiles`, Agentes Locales y Presets USB *(Completado)*

**Objetivo:** Permitir análisis documental efímero en RAM sin tocar el USB en solo lectura, integrar cartografía offline en archivo único `.pmtiles` sin dependencias externas, facilitar la conexión con agentes/IDEs de programación locales y estandarizar el armado de kits USB mediante perfiles curados.

- [x] **RAG Efímero en RAM (`packages/launcher` y `core/rag-engine`):** Índice SQLite `:memory:` por sesión (`POST /api/session/upload`, `GET / DELETE /api/session/docs`, *Drag & Drop* de `.pdf`/`.md`/`.txt` <= `25 MiB`) fusionado vía RRF con la biblioteca permanente del USB bajo citas `[Sesión]` y `0` escrituras en disco.
- [x] **Panel de Agentes / IDEs y Benchmark Local (`packages/launcher`):** Snippets listos para copiar en 1 clic hacia `/v1` (Cline, Continue, OpenCode, `curl`) y benchmark en solo lectura (`POST /api/benchmark`) de velocidad secuencial USB (`MB/s`) y latencia RAG híbrida (`ms`).
- [x] **Mapas Offline `.pmtiles` (`packages/launcher` y `packages/usb-builder`):** Servidor HTTP `Range` RFC 9110 (`206 Partial Content` / `416` en bloques de `64 KiB`), lector/visor interactivo PMTiles v3 en JS puro (raster + inspector MVT, `0 %` CDNs) y verificación `SHA-256` de `maps/` en `CHECKSUMS.sha256`.
- [x] **Presets Curados (`usb-builder init`):** Subcomando `usb-builder init --preset <dev|survival|medical> --out <dir>` y `--list-presets` que estructura el kit (`docs/`, `models/`, `engines/`, `maps/`, `zim/`), `manifest.toml`, `models/catalog.toml` y `README_USB.txt` sin conexiones a Internet.
