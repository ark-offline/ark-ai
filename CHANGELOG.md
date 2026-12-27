# Registro de Cambios (`CHANGELOG`)

Todos los cambios relevantes de `ark-ai` se documentan en este archivo.

El formato se basa en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/), y este proyecto adhiere a [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

## [1.7.1] - 2026-12-27

### Added
- **Identidad Visual Unificada (`packages/launcher`):** Reemplazo del ícono anterior `"A"` en el estado vacío y `<link rel="icon">` / `GET /favicon.ico` por el isotipo geométrico del zorro de [`docs/assets/logo.svg`](docs/assets/logo.svg) embebido inline/percent-encoded (sin URLs `http://` o `https://` literales).
- **Spectre Mode — Modo Incógnito / Rastros Cero (`packages/launcher`):**
  - Toggle **Spectre Mode** en la barra superior con indicador visual activo y botón rápido **Purge / Clear**.
  - Con Spectre Mode activo: 0 escrituras en `localStorage` ni `sessionStorage`; al desactivarlo, iniciar una nueva conversación o presionar **Purge / Clear**, purga al instante el DOM, el buffer de entrada, la imagen adjunta y el índice RAG efímero en RAM (`:memory:`).
  - Listeners `beforeunload` / `pagehide` para limpiar estado en memoria y disparar `POST /api/session/clear` (`sendBeacon`) / `DELETE /api/session/docs`.
  - Middleware HTTP estricto que aplica `Cache-Control: no-store, no-cache, must-revalidate` y `Pragma: no-cache` a todas las respuestas de `/api/chat`, `/api/chat/stream` y `/api/session/*`.
- **Inglés (`en`) como Idioma Principal + Selector `EN / ES` en Vivo:**
  - `packages/launcher`: interfaz completa en inglés por defecto (sidebar, tarjetas de inicio, placeholders, modales, Spectre Mode, Search, Maps y Agents/API) con selector `EN / ES` en la barra superior sin recargar la página (persistencia en `localStorage` desactivada en Spectre Mode).
  - `packages/usb-builder`: inglés por defecto tanto en la ventana nativa `egui` ([`src/gui.rs`](packages/usb-builder/src/gui.rs)) como en el Web Wizard (`--web`), con selector `EN / ES` en el header superior.
- **Acciones Modernas de Chat IA (`packages/launcher`):** Edición inline y reenvío de mensajes del usuario (truncando desde ese turno), regeneración de la última respuesta del asistente, botón **Stop** durante streaming SSE (`AbortController`), **Copy** por mensaje y **Copy code** en bloques Markdown con feedback `Copied`, y gestión de conversaciones en el sidebar fuera de Spectre Mode (renombrar inline, eliminar y exportar a `.md`).
- **Ventana Nativa de Escritorio en `usb-builder` (`native-gui`):** Interfaz gráfica 100 % en Rust con `eframe 0.29` (backend `glow`/OpenGL, sin `wgpu`/DX12) y `rfd 0.15` (diálogos nativos + Drag & Drop), conservando el Web Wizard (`--web` y `linux-x86_64-musl` 100 % estático) y desacoplamiento limpio de consola en Windows (`FreeConsole`) solo al abrir con doble clic.

### Fixed
- **Glifos de flecha en `egui` (`packages/usb-builder/src/gui.rs`):** Reemplazo de `→` (U+2192) por ASCII `->` para evitar caracteres faltantes en la fuente por defecto de `egui`.

### Measured (`v1.7.1` `--release` `+crt-static`, Windows x86_64)
- `launcher.exe`: `6.89 MiB` (`7.23 MB`) | `usb-builder.exe` (`--features native-gui`): `7.83 MiB` (`8.21 MB`).
- Suite de tests del workspace: `92 / 92` en verde (`hw-probe` 7, `launcher` 40, `rag-engine` 12, `tier-selector` 12, `usb-builder` 21).

## [1.6.0] - 2026-12-23

### Added
- **Experiencia Zero-CLI (Doble Clic) e Ícono Nativo Windows (`packages/launcher` y `packages/usb-builder`):**
  - Nuevo ícono multi-resolución del zorro [`docs/assets/ark.ico`](docs/assets/ark.ico) (`16`, `32`, `48`, `64` DIB + `256` PNG) generado desde `docs/assets/logo.svg` y embebido mediante `build.rs` + `rc.exe` (solo en targets Windows MSVC, `0` crates externos, compatible con `x86_64-win7-windows-msvc` y `+crt-static`) para `launcher.exe` y `usb-builder.exe`.
  - Flag `--no-open` en `launcher` (conservando `--no-browser` como alias) para desactivar la auto-apertura del navegador predeterminado del SO (`cmd /C start` en Windows, `open` en macOS, `xdg-open` en Linux) en entornos headless.
- **Asistente Visual Local (Web Wizard) en `usb-builder`:**
  - Al ejecutar `usb-builder` sin argumentos (doble clic) o con `usb-builder ui [--port <u16>] [--no-open]`, levanta un servidor HTTP/1.1 ligero en `127.0.0.1:8090` (o puerto libre) basado únicamente en `std::net` (sin `tokio`/`axum`, `0 %` tráfico externo) con la misma estética oscura minimalista (`#0f0f10`) embebida con `include_str!`.
  - Flujo guiado en 4 pasos: **1) Perfil** (`dev`, `survival`, `medical`, `custom`), **2) Contenido** (documentos, mapas `.pmtiles`, `.zim`, `.gguf`, motor y `launcher` autodetectado), **3) Destino USB** (detector automático de unidades montadas en Windows/Linux/macOS + ruta manual), **4) Construir y Verificar** (`init` → copia → `pack` → `verify` en segundo plano con progreso en vivo, resumen `CHECKSUMS.sha256` y cierre limpio desde la interfaz).

## [1.5.0] - 2026-12-23

### Added
- **RAG Efímero en RAM con Citas `[Sesión]` (`core/rag-engine` y `packages/launcher`):** Nueva ingesta en memoria (`KnowledgeBase::ingest_bytes` sobre SQLite `:memory:` con límites seguros de `25 MiB` por archivo y `100 MiB` totales en RAM, `0` escrituras en el USB), endpoints `POST /api/session/upload` (`.pdf`, `.md`, `.txt`), `GET / DELETE /api/session/docs` y `GET /api/session/docs/{filename}`, fusión RRF con el índice permanente del USB marcando citas `[Sesión] [Archivo.pdf - pág. X]` y soporte de *Drag & Drop* + chips de limpieza en el composer web.
- **Panel de Conexión para Agentes / IDEs Locales y Benchmark Offline (`packages/launcher`):** Panel interactivo en la UI con URL base activa (`/v1`) y configuraciones listas para copiar en 1 clic para **Cline**, **Continue**, **OpenCode** y `curl` / SDK OpenAI compatible, junto al endpoint `POST /api/benchmark` que mide en modo solo lectura la velocidad secuencial del medio USB (`MB/s`) y la latencia promedio de consulta híbrida RRF (`ms`).
- **Mapas Offline `.pmtiles` y Presets de `usb-builder init` (`packages/launcher` y `packages/usb-builder`):**
  - Descubrimiento en solo lectura de `<base_dir>/maps/*.pmtiles` (`GET /api/maps`) y servidor HTTP `Range` conforme a RFC 9110 (`GET / HEAD /api/maps/{*filename}`, `Accept-Ranges: bytes`, `206 Partial Content`, `416 Range Not Satisfiable`, streaming acotado en bloques de `64 KiB`, bloqueo anti-*path traversal* y protección PIN en `--lan`).
  - Visor interactivo **PMTiles v3** en JS puro (0 % CDNs / dependencias externas) con lectura de encabezado binario de `127` bytes, descompresión local `DecompressionStream('gzip')`, índice espacial en curva de Hilbert, *pan/zoom* en `<canvas>` para teselas raster (`PNG`/`JPEG`/`WebP`/`AVIF`) e inspector de cobertura/coordenadas para teselas vectoriales (`MVT`), más integración de `maps_dir` y `[[maps]]` en `CHECKSUMS.sha256`.
  - Nuevo subcomando `usb-builder init --preset <dev|survival|medical> --out <dir>` (y `--list-presets`) que genera `0 %` tráfico de red creando la estructura limpia (`docs/`, `models/`, `engines/`, `maps/`, `zim/`), `manifest.toml`, `models/catalog.toml` y `README_USB.txt` curados por perfil.

## [1.4.0] - 2026-12-14

### Added
- **Arquitectura Multi-Engine (`core/tier-selector` y `packages/launcher`):** Soporte declarativo de motor por modelo (`engine = "llama-cpp" | "strata"`) en `catalog.toml`, resolución portable retrocompatible en `engines/<engine>/` (`engines/<backend>/llama-server[.exe]`, `engines/llama-cpp/`, `engines/strata/strata[.exe]`) con bloqueo de *path traversal*, hot-swap multi-motor en `EngineSupervisor` siempre confinado a `127.0.0.1:8081` y campos `engine` / `engine_available` en `GET /api/models` reflejados en la UI web.
- **API Local Compatible con OpenAI (`packages/launcher`):** Nuevos endpoints `GET /v1/models` y `POST /v1/chat/completions` (proxy transparente JSON y SSE `"stream": true` hacia `127.0.0.1:8081`), protegidos por `lan_pin_auth_middleware` en `--lan`, serializados por el `Semaphore` de inferencia y con respuesta `503` estructurada cuando el motor no está activo.
- **Visión Multimodal (`mmproj` + `image_data_url`):** Validación segura de proyectores `mmproj` dentro de `models/` (degradando con warning a solo texto si falta el archivo y excluyendo `mmproj-*.gguf` del selector de LLMs), soporte de `image_data_url` (`data:image/`, máximo `5 MiB`) en `POST /api/chat` y `/api/chat/stream` formateado en payload OpenAI multimodal, botón **Adjuntar imagen** 100 % client-side (`FileReader.readAsDataURL`) con miniatura en `index.html` y cliente HTTP dedicado de streaming con `connect_timeout(15s)` sin corte total de `120s`.
- **Selector de Personas Tácticas Offline (`packages/launcher`):** Ampliación de `prompt_profile` manteniendo retrocompatibilidad con `strict_rag` y `free_technical`, sumando `field_medical` (primeros auxilios con citas obligatorias y límites diagnósticos) y `code_engineer` (programación, scripts y reparación de sistemas), reflejados en las 4 opciones del selector web.
- **Catálogo Maestro (`docs/catalog.master.toml`):** Referencia multi-motor organizada por tier y tamaño de USB (16/32/64/128 GB), incluyendo `Qwen 3.8 Flash Next SC117` (`strata`), `Nemotron 3.5 Bolt`, `Llama 3.1 8B Abliterated`, `Qwen3-VL 8B Abliterated` (`mmproj`), `Gemma 4 12B Heretic`, `GLM 4.7 Flash Heretic`, `Qwen 3.8 27B Uncensored` y `Qwen 3.6 35B MoE Abliterated`.
- **Empaquetado `strata`, Tor Opt-In Aislado y APKs Android (`packages/usb-builder`):** Soporte verificado por `SHA-256` en `manifest.toml` y `CHECKSUMS.sha256` para `strata_bin` (`engines/strata/`), `tor_dir` / `tor_bin` (`plugins/tor/` + scripts separados `INICIAR_TOR_PORTABLE_WINDOWS.bat` / `iniciar_tor_portable_linux.sh` con advertencia explícita de red externa fuera del núcleo `ark-ai`) y `[[android_apks]]` (`apps/android/`, ej. `PrivateLM.apk` para sideloading offline).

## [1.3.0] - 2026-12-11

### Added
- **Detección Nativa de GPUs AMD e Intel (`core/hw-probe` y `core/tier-selector`):** Consulta nativa en `< 5 ms` mediante Win32 DXGI (`IDXGIFactory1::EnumAdapters1`, filtrando *Microsoft Basic Render Driver* `0x1414` y adaptadores sin VRAM) en Windows y lector puro de `/sys/class/drm/card*/device/` (`0x1002` AMD + `mem_info_vram_total`, `0x8086` Intel) en Linux, aprovechando la VRAM detectada sobre `ComputeBackend::Vulkan` para escalar `-ngl` y `ModelCompatibility` con precisión anti-OOM.
- **Búsqueda Híbrida Offline y `SCHEMA_VERSION = 2` (`core/rag-engine` y `packages/launcher`):** Nueva tabla `chunk_vectors` con embeddings deterministas locales normalizados L2 de `256` dimensiones (`f32` little-endian, tolerantes a errores de tipeo y variaciones morfológicas), fusión de rankings `FTS5 BM25` + similitud coseno mediante **Reciprocal Rank Fusion (RRF)** (`1.0 / (60.0 + rank)`), migración automática `v1 -> v2` en modo escritura, retrocompatibilidad estricta en `open_read_only` para USBs con bases `v1`, parámetro `mode=hybrid|fts` en `GET /api/search` y selector **Híbrido (FTS5 + Vector)** / **Solo FTS5** en la UI web.
- **Integración Opcional de `kiwix-serve` (`packages/launcher` y `packages/usb-builder`):** Autodescubrimiento de `<base_dir>/plugins/kiwix/kiwix-serve[.exe]` y `<base_dir>/biblioteca/zim/*.zim`, supervisión aislada en `127.0.0.1:8082` (`KiwixSupervisor`), proxy inverso de solo lectura `GET /api/kiwix/{*path}` protegido por PIN en Modo LAN, pestaña **Enciclopedia Offline (Kiwix)** en la UI embebida y soporte opcional `kiwix_bin` / `kiwix_sha256` en `usb-builder pack`.

## [1.2.0] - 2026-12-10

### Added
- **Modo Servidor LAN 100 % Offline (`packages/launcher`):** Flags opt-in `--lan` (bindea `axum` a `0.0.0.0:<port>` manteniendo `llama-server` estrictamente aislado en `127.0.0.1:8081`), `--pin <codigo>` (o PIN aleatorio uniforme de 6 dígitos generado en arranque con `getrandom`) y `--no-auth`, detección de IPv4 LAN mediante consulta de ruteo UDP sin tráfico externo (`detect_lan_ipv4`) y generación de código QR en SVG 100 % offline (`qrcode`, `GET /api/lan-info`).
- **Autenticación por PIN y Cola de Inferencia (`packages/launcher`):** Middleware `lan_pin_auth_middleware` basado en `ConnectInfo<SocketAddr>` (acceso directo para el host en loopback `127.0.0.1`/`::1` y sesión `HttpOnly` en tiempo constante vía `POST /api/auth/pin` para dispositivos móviles en LAN) junto a serialización de inferencia con `tokio::sync::Semaphore` (1 permiso + evento SSE `queue` con posición en espera).
- **Visor Documental y Citas PDF Clickeables (`GET /api/docs/{*path}`):** Endpoint seguro de solo lectura confinado a `<base_dir>/biblioteca/` mediante validación sintáctica y `std::fs::canonicalize` anti-*path traversal*, sirviendo `.pdf`, `.md` y `.txt` con `Content-Disposition: inline` para abrir los manuales citados directamente en la página exacta (`#page=X`).
- **Productividad en Campo y UI Mobile-First (`packages/launcher/assets/index.html`):** Favicon SVG geométrico inline + `GET /favicon.ico` (0 % `404`), 5 chips de acceso rápido de emergencia a 1 clic sobre FTS5, persistencia automática de conversación en `localStorage` (apta para USBs en solo lectura), botón **Exportar `.md`** (`ark-ai-sesion-YYYYMMDD-HHMM.md`) y diseño responsive `@media (max-width: 768px)` para celulares y tablets.
- **Scripts Plug-and-Play LAN (`packages/usb-builder`):** Generación automática de `INICIAR_SERVIDOR_LAN_WINDOWS.bat` (`CRLF`) e `iniciar_servidor_lan_linux.sh` (`LF` + `+x`) incluidos en `CHECKSUMS.sha256`.

## [1.1.0] - 2026-12-08

### Added
- **Catálogo Multi-Modelo y Evaluación Dinámica (`core/tier-selector`):** Soporte para `<usb>/models/catalog.toml` combinado con autodescubrimiento de archivos `*.gguf` en disco (detectando automáticamente modelos `abliterated`), evaluando compatibilidad frente al host (`Optimal`, `Partial` con offload híbrido anti-OOM o `Incompatible`) y plantilla `docs/catalog.example.toml`.
- **Hot-Swap de Motor y Perfiles de Prompt (`packages/launcher`):** Nuevos endpoints `GET /api/models` y `POST /api/engine/switch` (con protección anti-*path traversal*) para cambiar el modelo `.gguf` y su backend en caliente sin reiniciar `launcher`, además del selector de `prompt_profile` (`strict_rag` anti-alucinación vs. `free_technical` para modelos abliterados).
- **Streaming SSE en Vivo y Botón Detener (`POST /api/chat/stream`):** Transmisión incremental de eventos `sources`, `token`, `done` (`tokens`, `ttft_ms`, `elapsed_ms`, `tok_per_sec`) y `error`, abortando de inmediato la conexión TCP contra `llama-server` cuando el operador presiona **Detener** (`AbortController`), manteniendo intacto `POST /api/chat`.
- **Telemetría Instantánea (`GET /api/telemetry` y `hw_probe::probe_memory_fast`):** Consulta sub-milisegundo de RAM libre/total (sin invocar `nvidia-smi`) integrada en la barra superior de telemetría en vivo de la UI web offline.
- **Empaquetado de `catalog.toml` en `packages/usb-builder`:** Nuevo campo opcional `catalog_path` en `manifest.toml` con validación de sintaxis TOML previa, copia automática a `<dest_dir>/models/catalog.toml` e inclusión en `CHECKSUMS.sha256`.

## [1.0.0] - 2026-12-07

### Added
- **Congelación de Esquema SQLite (`SCHEMA_VERSION = 1`):** `core/rag-engine` fija y valida `PRAGMA user_version = 1` en `knowledge.sqlite`, rechazando con mensajes claros bases con versiones incompatibles para proteger la integridad en despliegues de largo plazo.
- **Soporte para Medios USB Protegidos contra Escritura (`open_read_only`):** Nueva API `KnowledgeBase::open_read_only` basada en `SQLITE_OPEN_READ_ONLY` adoptada por `packages/launcher` y `packages/usb-builder verify`, permitiendo operar desde pendrives o tarjetas SD en modo físico de solo lectura sin intentar migraciones ni escrituras en el medio.
- **Documento de Entrega Arquitectónica (`docs/HANDOFF.md`):** Guía integral de arquitectura congelada en `v1.0.0`, contratos SQLite/HTTP/USB, protocolo de verificación *air-gapped*, disparo de releases y hoja de evolución para `v1.1.0+`.

### Changed
- **Estabilización General `v1.0.0`:** Auditoría de producción completada en los 5 crates del workspace confirmando 0 llamadas a `.unwrap()`, `.expect()` o `panic!` en código no-test y actualización de documentación oficial (`README.md`, `docs/ROADMAP.md`).

## [0.3.0] - 2026-12-07

### Added
- **`packages/usb-builder` (`2.98 MiB` en `--release`):** CLI autónomo con subcomandos `index`, `pack` y `verify` para ensamblar distribuciones USB 100 % offline, validando artefactos fuente por `SHA-256` en streaming (`64 KiB`), indexando `biblioteca/` hacia `rag/knowledge.sqlite`, generando scripts plug-and-play (`INICIAR_WINDOWS.bat` con `CRLF` e `iniciar_linux.sh` con `LF` + `+x`) y emitiendo/verificando `CHECKSUMS.sha256` junto a una sonda de integridad SQLite FTS5.
- **Plantilla de Manifiesto (`docs/manifest.example.toml`):** Configuración de referencia documentada para armar kits USB personalizados con motores `llama-server` y modelos `.gguf`.
- **Pipeline Automático de Releases (`.github/workflows/release.yml`):** Construcción multiplataforma al publicar tags `v*` generando `ark-ai-<tag>-windows-x86_64.zip`, `ark-ai-<tag>-linux-x86_64.tar.gz` y `SHA256SUMS.txt` publicados automáticamente en GitHub Releases (más actualización a `actions/checkout@v5` en CI).
- **Mediciones empíricas `v0.3.0`:** Registro en `README.md` del tamaño exacto del binario `usb-builder` (`2.98 MiB` / `3.12 MB`).

## [0.2.0] - 2026-12-06

### Added
- **`core/rag-engine`:** Motor documental 100 % offline sobre `rusqlite` (`bundled`, cero dependencia de `sqlite3.dll`/`libsqlite3.so` del host) con índice virtual `FTS5` (`unicode61 remove_diacritics 2` para búsquedas en español con o sin tildes), deduplicación incremental por `SHA-256`, ingesta recursiva de `.pdf` (página por página vía `lopdf`), `.md` y `.txt`, sanitización de consultas FTS5 y formateador `format_rag_context` con citas estrictas `[Archivo.pdf - pág. X]`.
- **Búsqueda sin IA (`GET /api/search`):** Nuevo endpoint en `packages/launcher` que ejecuta búsquedas `BM25` sobre `<base_dir>/rag/knowledge.sqlite` en `~1.14 ms` de forma completamente independiente de `llama-server` (operativo incluso en estado `MissingAssets`).
- **Chat con Biblioteca RAG (`POST /api/chat` y `GET /api/status`):** Exposición de `rag_status` (`Ready` | `MissingDb`), soporte de `use_rag` (activo por defecto) inyectando los fragmentos recuperados en el *system prompt* anti-alucinación y devolución del arreglo `sources` con las citas exactas empleadas.
- **Consola Web Dual 100 % Offline (`assets/index.html`):** Interfaz actualizada (0 % CDNs / Google Fonts) con tarjeta diagnóstica de biblioteca SQLite y pestañas **Búsqueda Instantánea (Sin IA)** y **Chat con Biblioteca (RAG)** con chips verificables de fuentes.
- **Mediciones empíricas `v0.2.0`:** Registro en `README.md` de tamaño binario (`4.58 MiB`), RAM en reposo con `knowledge.sqlite` activa (`7.81 MiB` Private / `21.27 MiB` Working Set) y latencia `GET /api/search` (`1.14 ms` promedio).

## [0.1.0] - 2026-12-04

### Added
- **Workspace y Gobernanza (`ark-ai`):** Inicialización del workspace Rust (`edition = "2024"`, `resolver = "2"`), reglas innegociables en `AGENTS.md` / `CLAUDE.md`, política `.agents/rules/00-offline-strict.md` y CI multiplataforma (`ubuntu-latest` + `windows-latest`).
- **`core/hw-probe`:** Autodetección 100 % offline de RAM total y disponible, núcleos físicos/lógicos (`sysinfo`), extensiones CPU SIMD (`AVX2`, `AVX-512`), runtime Vulkan local y GPUs NVIDIA mediante `nvidia-smi` con parser puro testeable sin GPU.
- **`core/tier-selector`:** Motor determinista `select_execution_plan` que clasifica el host en `Tier1Emergency`, `Tier2Standard` o `Tier3High` sobre backends `Cuda`, `Vulkan`, `CpuAvx2`, `CpuGeneric` o `BitNet`, aplicando offload parcial seguro en GPUs de 4 GB VRAM y generando argumentos `llama-server` restringidos a `127.0.0.1`.
- **`packages/launcher`:** Orquestador portable *zero-install* (`2.86 MiB` en `--release`) con resolución de rutas relativas al ejecutable, supervisión y cierre limpio (`Ctrl+C`) del subproceso `llama-server`, servidor local `axum` (`GET /`, `GET /api/status`, `POST /api/chat` con *system prompt* anti-alucinación), consola web oscura 100 % embebida (0 % CDNs / Google Fonts) y degradación elegante (`MissingAssets`).
- **Mediciones empíricas `v0.1.0`:** Documentación en `README.md` de peso binario, tiempo de arranque en frío hasta HTTP 200 y consumo de memoria RAM en reposo sobre hardware real.
