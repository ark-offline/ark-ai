<img src="assets/logo.svg" alt="Ark" width="64" />

# `ark-ai` (`v1.7.1`)

> **Kit portable de IA y conocimiento crítico 100 % offline en Rust con experiencia zero-CLI (doble clic): ventana nativa `egui`/`glow` en `usb-builder` (con fallback `--web`), identidad unificada del zorro, Spectre Mode (rastros cero en navegador + purga en RAM y cabeceras `no-store`), inglés por defecto + selector `EN / ES` en vivo, controles modernos de chat IA, RAG efímero en RAM (`:memory:`), mapas offline (`.pmtiles` v3), arquitectura Multi-Engine (`llama-cpp` + `strata`), API local OpenAI-compatible (`/v1/chat/completions`), visión multimodal (`mmproj`), autodetección GPU NVIDIA/AMD/Intel, búsqueda híbrida (`FTS5` + vectorial local), Kiwix (`.zim`), Modo Servidor LAN con QR offline y 0 % dependencias de red en runtime.**

**[English](../README.md)** | **Español**

[![CI](https://github.com/ark-offline/ark-ai/actions/workflows/ci.yml/badge.svg)](../.github/workflows/ci.yml)
[![Release](https://github.com/ark-offline/ark-ai/actions/workflows/release.yml/badge.svg)](../.github/workflows/release.yml)
[![Version: 1.7.1](https://img.shields.io/badge/version-1.7.1-success.svg)](../CHANGELOG.md)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](../LICENSE)

---

## Screenshots

| Asistente USB nativo (`egui` / `glow`) | Launcher Chat + RAG Híbrido |
| :---: | :---: |
| ![Ventana nativa de Ark USB Builder](assets/screenshots/wizard-native.png) | ![Chat de Ark Launcher con citas RAG verificadas](assets/screenshots/launcher-chat-rag.png) |
| **Mapas Offline (`.pmtiles` v3)** | **Agentes / API y Diagnóstico de Hardware** |
| ![Visor de mapas offline PMTiles](assets/screenshots/launcher-maps.png) | ![Panel de API OpenAI local y hardware](assets/screenshots/launcher-agents-hw.png) |

---

## Flujo Zero-CLI (Doble Clic — `v1.7.1`)

- **Armar el USB (`usb-builder`):** Hacé doble clic en `usb-builder.exe` (o ejecutá `./usb-builder` / `usb-builder ui`) para abrir la **ventana nativa en Rust** (`eframe`/`egui` con backend `glow` OpenGL + `rfd` para diálogos nativos y Drag & Drop) en Windows 7/10/11 y macOS, con selector `EN / ES` y 4 pasos (**Profile**, **Content**, **USB Target**, **Build**). Usá `usb-builder ui --web` (o el binario estático `linux-x86_64-musl`) para abrir el Web Wizard en `127.0.0.1:8090`. Todos los subcomandos CLI existentes se mantienen intactos.
- **Usar Ark (`launcher`):** Hacé doble clic en `launcher.exe` (o `./launcher`) para detectar hardware, iniciar servicios locales en `127.0.0.1` y abrir la consola web automáticamente. Activá **Spectre Mode** en la barra superior para 0 escrituras en `localStorage`/`sessionStorage` y purga instantánea del RAG en RAM (`:memory:`). Usá `--no-open` (o `--no-browser`) para entornos headless.
- **Identidad Unificada y Controles Modernos:** Isotipo del zorro unificado ([`assets/logo.svg`](./assets/logo.svg) + [`assets/ark.ico`](./assets/ark.ico)), inglés por defecto con selector `EN / ES` instantáneo, edición y reenvío de mensajes, regeneración, botón **Stop** (SSE `AbortController`), copia de mensajes/código y gestión de conversaciones (renombrar, eliminar y exportar `.md`).

---

## Propuesta de Valor

Cuando cae la infraestructura eléctrica o de telecomunicaciones, las soluciones de IA basadas en la nube o en contenedores pesados dejan de ser útiles. **`ark-ai`** transforma una memoria USB, tarjeta SD o SSD externo en una estación autónoma de consulta documental crítica:

- **100 % Offline en Runtime:** Cero conexiones salientes, cero CDNs, cero Google Fonts, cero telemetría. Diseñado para entornos *air-gapped* sobre `127.0.0.1`.
- **Cero Instalación en el Host:** Ejecución portable sin permisos de Administrador, sin modificar el Registro de Windows ni depender de `sqlite3.dll` / `libsqlite3.so` externas (`rusqlite` compilado estáticamente en modo `bundled`).
- **Arsenal Multi-Modelo Abliterado con Hot-Swap (`v1.1.0`):** Escanea `models/catalog.toml` y cualquier `*.gguf` presente en el USB, evalúa automáticamente su compatibilidad frente al hardware actual (`Optimal`, `Partial` con offload híbrido anti-OOM o `Incompatible`) y permite cambiar de modelo y perfil de prompt en caliente sin reiniciar `launcher`.
- **Streaming SSE en Vivo y Telemetría Instantánea (`v1.1.0`):** Transmisión de tokens en tiempo real con botón **Detener** (`AbortController`) que corta al instante el cómputo en `llama-server`, más telemetría en vivo de `tokens/s`, `TTFT (ms)` y RAM libre.
- **Modo Servidor LAN Colaborativo y Visor PDF (`v1.2.0`):** Con `--lan`, comparte la estación con teléfonos y tablets en la misma red local sin Internet mediante código **QR en SVG 100 % offline**, protección por PIN de 6 dígitos (manteniendo `llama-server` aislado en `127.0.0.1:8081`), cola de inferencia ordenada (`tokio::sync::Semaphore`), citas PDF clickeables que abren la página exacta (`GET /api/docs/{*path}#page=X`), chips de emergencia a 1 clic y exportación de sesiones a `.md`.
- **GPUs AMD/Intel, Búsqueda Híbrida `v2` y Kiwix Opcional (`v1.3.0`):**
  - **Detección GPU Multi-Fabricante:** Enumeración nativa en `< 5 ms` vía Win32 DXGI en Windows y `/sys/class/drm` (`sysfs`) en Linux para GPUs AMD, Intel y NVIDIA, ajustando `-ngl` sobre Vulkan con precisión anti-OOM.
  - **Búsqueda Híbrida (`SCHEMA_VERSION = 2`):** Combina `SQLite FTS5` (`BM25`) + similitud coseno sobre vectores locales normalizados L2 de `256` dimensiones mediante **Reciprocal Rank Fusion (RRF)** para recuperar manuales incluso con errores de tipeo.
  - **Enciclopedia Offline Kiwix (`.zim`):** Si detecta `plugins/kiwix/kiwix-serve[.exe]` y `biblioteca/zim/*.zim`, levanta `kiwix-serve` aislado en `127.0.0.1:8082` y lo expone en `/api/kiwix/` (con soporte LAN protegido por PIN).
- **Multi-Engine, API OpenAI Transparente, Visión `mmproj`, Personas y Plugins Aislados (`v1.4.0`):**
  - **Multi-Engine (`llama-cpp` + `strata`):** Cada entrada de `models/catalog.toml` puede declarar `engine = "llama-cpp"` o `"strata"`. `launcher` resuelve `engines/<engine>/<engine>[.exe]` manteniendo retrocompatibilidad con `engines/<backend>/llama-server[.exe]`, muestra el badge del motor y su disponibilidad en `GET /api/models` y ejecuta hot-swap siempre confinado a `127.0.0.1:8081`.
  - **API Local Compatible con OpenAI:** `GET /v1/models` y `POST /v1/chat/completions` (proxy transparente JSON y SSE `"stream": true` hacia `127.0.0.1:8081` con `connect_timeout` de `15 s` sin corte por duración total de stream), protegidos por PIN en `--lan`, serializados por el `Semaphore` de inferencia y con respuesta `503` limpia cuando no hay motor activo.
  - **Visión Multimodal (`mmproj`) y Adjunto de Imágenes:** Valida proyectores `mmproj = "<archivo.gguf>"` dentro de `models/` (degradando con aviso a solo texto si falta), acepta `image_data_url` (`data:image/`, máx. ~5 MiB) en `/api/chat` y `/api/chat/stream` y ofrece botón **Adjuntar imagen** 100 % client-side (`FileReader.readAsDataURL`) en la UI embebida.
  - **Selector de 4 Personas Tácticas Offline:** `Supervivencia RAG` (`strict_rag`), `Técnico / Código` (`code_engineer`), `Médico de campo` (`field_medical`, con citas estrictas y límites diagnósticos) y `Libre Abliterado` (`free_technical`).
  - **Catálogo Maestro y Plugins Aislados (`usb-builder`):** Plantilla [`catalog.master.toml`](./catalog.master.toml) organizada por tier/tamaño de USB (16–128 GB), más empaquetado opcional verificado por `SHA-256` para `engines/strata/`, `apps/android/` (sideloading offline como `PrivateLM.apk`) y `plugins/tor/` (opt-in aislado con scripts separados que advierten requerir conexión a red fuera del núcleo offline de `ark-ai`).
- **RAG Efímero en RAM, Mapas Offline `.pmtiles`, Panel de Agentes Locales y Presets USB (`v1.5.0`):**
  - **RAG Efímero en RAM (*Drag & Drop* en Sesión):** Índice SQLite `:memory:` por sesión (`POST /api/session/upload` y `DELETE /api/session/docs` para `.pdf`, `.md` y `.txt` hasta `25 MiB` por archivo con `0` escrituras en el USB) que se fusiona vía RRF con la biblioteca permanente del USB identificando fuentes como `[Sesión] [Archivo.pdf - pág. X]`.
  - **Panel de Agentes / IDEs y Benchmark Offline:** Panel integrado con URL base `/v1` y configuraciones listas para copiar en 1 clic hacia **Cline**, **Continue**, **OpenCode** y `curl`, junto a `POST /api/benchmark` (velocidad de lectura secuencial del medio USB en `MB/s` + latencia híbrida RAG en `ms`, 100 % solo lectura).
  - **Mapas Offline en Archivo Único (`.pmtiles`):** Servidor HTTP `Range` conforme a RFC 9110 (`GET` / `HEAD /api/maps/{*filename}`, `206 Partial Content`, `416 Range Not Satisfiable`, streaming en bloques de `64 KiB` sin cargar archivos grandes en RAM) y visor **PMTiles v3** en JS puro (`0 %` CDNs, *pan/zoom* en `<canvas>` para teselas raster `PNG`/`JPEG`/`WebP`/`AVIF` e inspector de grilla/cobertura Hilbert para vector `MVT`).
  - **Presets Curados (`usb-builder init`):** Subcomando `usb-builder init --preset <dev|survival|medical> --out <dir>` y `--list-presets` que estructura las carpetas limpias (`docs/`, `models/`, `engines/`, `maps/`, `zim/`) junto a `manifest.toml`, `models/catalog.toml` y `README_USB.txt` sin descargas ni conexiones a red.
- **Compatible con Medios en Solo Lectura (Write-Protected USB/SD):** `launcher` y `usb-builder verify` abren `knowledge.sqlite` mediante `SQLITE_OPEN_READ_ONLY`, manteniendo retrocompatibilidad estricta con bases `SCHEMA_VERSION = 1` (FTS5 puro) y `SCHEMA_VERSION = 2` (Híbrido).
- **Degradación Elegante Real (Con o Sin IA):**
  - **Búsqueda Instantánea (Sin IA):** Búsqueda léxica **SQLite FTS5** tolerante a tildes en español (`~1.14 ms` de latencia) que funciona siempre que exista `knowledge.sqlite`, incluso sin GPU ni modelo `.gguf`.
  - **Chat con Biblioteca (RAG):** Inyecta evidencia local verificada y exige citas exactas `[Archivo.pdf - pág. X]`.

---

## Compatibilidad Multiplataforma y Artefactos de Release

El flujo oficial de GitHub Releases ([`.github/workflows/release.yml`](../.github/workflows/release.yml)) compila y empaqueta binarios portables verificados en `SHA256SUMS.txt`:

| Sistema Operativo | Target Rust | Paquete de Release | Notas de Portabilidad |
| :--- | :--- | :--- | :--- |
| **Linux** *(Ubuntu, Debian, Arch, Tails, Qubes OS)* | `x86_64-unknown-linux-musl` | `ark-ai-<tag>-linux-x86_64-musl.tar.gz` | Binario estático `musl` + SQLite embebido (`0` dependencia de `glibc` o `libsqlite3.so` del host) |
| **macOS Apple Silicon** *(M1 / M2 / M3 / M4)* | `aarch64-apple-darwin` | `ark-ai-<tag>-macos-aarch64.tar.gz` | macOS 11.0+; autodescubre `engines/metal/llama-server` o `engines/llama-cpp/llama-server` |
| **macOS Intel** | `x86_64-apple-darwin` | `ark-ai-<tag>-macos-x86_64.tar.gz` | macOS 10.15+ |
| **Windows 10 / 11** *(64-bit)* | `x86_64-pc-windows-msvc` | `ark-ai-<tag>-windows-x86_64.zip` | CRT estático (`+crt-static`, sin requerir VC++ Redistributable) + DXGI 1.1 |
| **Windows 7 SP1 Legacy** *(64-bit)* | `x86_64-win7-windows-msvc` | `ark-ai-<tag>-windows7-legacy-x86_64.zip` | Job dedicado NT `6.1` (`-Z build-std=std` + `+crt-static`, sin imports Win8+ `ProcessPrng`/`WaitOnAddress`) |

### Notas Rápidas de Ejecución por Plataforma

- **macOS (quitar atributo de cuarentena de Gatekeeper en binarios portables):**
  ```bash
  chmod +x ./launcher ./usb-builder
  xattr -d com.apple.quarantine ./launcher
  ./launcher
  ```
- **Linux / Tails / Qubes OS:**
  ```bash
  chmod +x ./launcher ./iniciar_linux.sh
  ./launcher
  ```
  - **Tails:** Ejecutá el kit desde el Almacenamiento Persistente (`/home/amnesia/Persistent/ark-ai`) o una partición montada con permiso `exec`, accediendo localmente a `http://127.0.0.1:8080`.
  - **Qubes OS:** Asigná el dispositivo de bloques USB a una **AppVM sin red** (`netvm = none`) para garantizar aislamiento físico y de hipervisor al ejecutar `./launcher`.

---

## Inicio Rápido (`v1.6.0`)

### Ejecutar el `launcher` desde código fuente

```bash
# Compilar y lanzar en modo aislado local (abre automáticamente http://127.0.0.1:8080)
cargo run --release -p launcher

# Modo Servidor LAN colaborativo (genera PIN de 6 dígitos + QR SVG offline para celulares/tablets)
cargo run --release -p launcher -- --lan

# Opciones para pruebas locales o entornos sin navegador gráfico
cargo run --release -p launcher -- --no-open --port 8089
```

---

## Armado del USB / SSD Portable (`usb-builder`)

`usb-builder` automatiza la indexación documental, el copiado estructurado de motores (`llama-server`, `strata`), modelos, `catalog.toml`, plugins aislados y APKs Android offline, la creación de scripts plug-and-play y la verificación criptográfica `SHA-256`. Podés partir de las plantillas comentadas en [`manifest.example.toml`](./manifest.example.toml), [`catalog.example.toml`](./catalog.example.toml) y [`catalog.master.toml`](./catalog.master.toml):

```bash
# 0. Listar perfiles curados (`dev`, `survival`, `medical`) e inicializar la estructura limpia del kit
cargo run --release -p usb-builder -- init --list-presets
cargo run --release -p usb-builder -- init --preset survival --out ./staging-survival

# 1. Indexar únicamente una carpeta de manuales (.pdf, .md, .txt) hacia SQLite Híbrido (esquema v2: FTS5 + vectores 256d)
cargo run --release -p usb-builder -- index \
  --biblioteca ./biblioteca \
  --db ./rag/knowledge.sqlite

# 2. Ensamblar una distribución USB completa (incluyendo models/catalog.toml, maps/ y validando SHA-256)
cargo run --release -p usb-builder -- pack \
  --manifest docs/manifest.example.toml \
  --out ./dist/ark-ai-usb

# 3. Auditar en campo (incluso en USB de solo lectura) que ningún archivo se haya corrompido
cargo run --release -p usb-builder -- verify \
  --dir ./dist/ark-ai-usb
```

### Estructura generada en la unidad USB

```text
<directorio-usb>/
├── launcher(.exe)                        # Orquestador portable + RAG RAM + Mapas PMTiles + Multi-Engine + LAN (~6.74 MiB)
├── INICIAR_WINDOWS.bat                   # Arranque aislado 127.0.0.1 en Windows (%~dp0launcher.exe)
├── iniciar_linux.sh                      # Arranque aislado 127.0.0.1 en Linux (+x)
├── INICIAR_SERVIDOR_LAN_WINDOWS.bat      # Arranque Modo Servidor LAN + PIN + QR en Windows (--lan)
├── iniciar_servidor_lan_linux.sh         # Arranque Modo Servidor LAN + PIN + QR en Linux (--lan, +x)
├── INICIAR_TOR_PORTABLE_WINDOWS.bat      # (Opcional opt-in) Arranque aislado Tor con advertencia de red
├── iniciar_tor_portable_linux.sh         # (Opcional opt-in) Arranque aislado Tor con advertencia de red (+x)
├── CHECKSUMS.sha256                      # Manifiesto SHA-256 compatible con usb-builder verify y sha256sum -c
├── rag/
│   └── knowledge.sqlite                  # Índice SQLite FTS5 + vectores 256d (SCHEMA_VERSION = 2, retrocompatible v1 RO)
├── biblioteca/                           # Manuales fuente crudos (.pdf, .md, .txt) + enciclopedias ZIM opcionales
│   ├── salud/
│   ├── energia/
│   └── zim/                              # (Opcional) Archivos *.zim servidos vía Kiwix (/api/kiwix/)
├── maps/                                 # (Opcional) Mapas offline *.pmtiles v3 servidos vía HTTP Range (/api/maps/)
├── apps/
│   └── android/                          # (Opcional) APKs offline para sideloading (ej. PrivateLM.apk)
├── plugins/
│   ├── kiwix/
│   │   └── kiwix-serve(.exe)             # (Opcional) Servidor ZIM aislado en 127.0.0.1:8082
│   └── tor/                              # (Opcional opt-in) Tor Portable aislado fuera del núcleo offline
├── engines/
│   ├── <cuda|vulkan|cpu-avx2|cpu-generic|bitnet>/
│   │   └── llama-server(.exe)            # Motor llama.cpp según el backend seleccionado
│   └── strata/
│       └── strata(.exe)                  # (Opcional) Motor alternativo compatible con OpenAI en 127.0.0.1:8081
└── models/
    ├── catalog.toml                      # Metadatos multi-modelo (`engine`, `mmproj`, `abliterated`, VRAM/RAM)
    ├── qwen3.8-flash-next-sc117.gguf     # Tier 1: Ejemplo sobre motor `strata`
    ├── qwen3-vl-8b-instruct-abliterated-q4_k_m.gguf
    ├── mmproj-qwen3-vl-8b-instruct-f16.gguf # Proyector multimodal opcional (visión)
    └── llama-3.1-8b-instruct-abliterated-q4_k_m.gguf
```

---

## Arquitectura del Workspace

```text
ark-ai/
├── core/
│   ├── hw-probe/        # Autodetección offline de CPU, SIMD, RAM, Vulkan y GPUs NVIDIA/AMD/Intel (DXGI + sysfs)
│   ├── tier-selector/   # Selección determinista, catálogo multi-modelo y evaluador CUDA/Vulkan anti-OOM
│   └── rag-engine/      # Motor híbrido SQLite FTS5 + vectores 256d RRF (esquema v2, retrocompatible v1 RO)
├── packages/
│   ├── launcher/        # Servidor axum (/api/search hybrid|fts, /api/docs, /api/kiwix, /v1/*, SSE, LAN PIN+QR) + UI
│   └── usb-builder/     # CLI de indexación, empaquetado USB (modelos, catalog.toml, kiwix, strata, tor, apk) y SHA-256
├── plugins/
│   ├── llama-cpp/       # Integración de binarios portables de llama-server
│   └── kiwix/           # Integración opcional de kiwix-serve portable (127.0.0.1:8082)
└── docs/
    ├── README.es.md          # Documentación completa en español
    ├── HANDOFF.md            # Arquitectura congelada, release flow y evolución futura
    ├── catalog.example.toml  # Plantilla básica de catálogo multi-modelo
    ├── catalog.master.toml   # Catálogo maestro Multi-Engine por tier/tamaño USB (16-128 GB)
    ├── manifest.example.toml # Plantilla declarativa para armar distribuciones USB
    ├── ROADMAP.md            # Hitos v1.0.0 -> v1.5.0
    └── IDEAS.md              # Decisiones arquitectónicas y tecnologías descartadas/aprobadas
```

---

## Mediciones Reales (`v0.1.0` — `v1.7.1`)

Mediciones empíricas obtenidas sobre Windows x86_64 (**AMD Ryzen 5 5600G** `6C/12T` `AVX2` + **AMD Radeon Graphics**, **16,174 MB RAM**, **NVIDIA GeForce GTX 1650 `4,096 MB` VRAM**; suite de tests `v1.7.1` del workspace: **`92 / 92` en verde** — `hw-probe` (7), `launcher` (40), `rag-engine` (12), `tier-selector` (12), `usb-builder` (21)):

| Versión | Binarios Release (`launcher` / `usb-builder`) | Arranque `launcher` a HTTP 200 | RAM Idle `launcher` (Private / Working Set) | Latencia `GET /api/search` (FTS5) | Capacidades Clave |
| :---: | :---: | :---: | :---: | :---: | :--- |
| **`v1.7.1`** | **`6.89 MiB` (`7.23 MB`) / `7.83 MiB` (`8.21 MB`)** *(`native-gui`)* | *(auto-open / `--no-open`)* | *(Spectre Mode + `no-store`)* | `~1.14 ms` | Logo zorro unificado, Spectre Mode, i18n `EN / ES`, acciones modernas de chat y ventana nativa `egui` (`glow` + `rfd`) en `usb-builder` |
| `v1.6.0` | *(ícono nativo `.ico` + Web Wizard embebido)* | *(auto-open / `--no-open`)* | *(wizard `std::net` sin `tokio`)* | `~1.14 ms` | Experiencia zero-CLI doble clic: ícono del zorro en `.exe`, Web Wizard en 4 pasos (`usb-builder ui`) y auto-apertura de navegador |
| `v1.5.0` | `6.74 MiB` (`7.07 MB`) / `3.16 MiB` (`3.32 MB`) | *(compatible RO / benchmark `/api/benchmark`)* | *(SQLite `:memory:` acotado + streaming `64 KiB`)* | `~1.14 ms` *(+ benchmark RRF en vivo)* | RAG efímero en RAM (`[Sesión]`), Mapas offline `.pmtiles` (HTTP `Range` + visor PMTiles v3), panel Agentes `/v1`, benchmark local y `usb-builder init --preset` |
| `v1.4.1` | `5.72 MiB` (`6.00 MB`) / `3.10 MiB` (`3.26 MB`) | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` | UI modular minimalista, releases multiplataforma (`musl`, macOS, Win7/10/11), Multi-Engine (`llama-cpp` + `strata`), API `/v1/*` OpenAI, Visión `mmproj` y Personas |
| `v1.3.0` | `5.59 MiB` (`5.86 MB`) / `3.06 MiB` (`3.21 MB`) | **1,196 ms** *(con SQLite RO + DXGI + `nvidia-smi`)* | **7.81 MiB** / **21.27 MiB** *(con DB activa)* | **1.14 ms** *(promedio 3 corridas)* | GPUs AMD/Intel (DXGI/`sysfs`), Búsqueda Híbrida RRF (`SCHEMA_VERSION = 2`, retrocompatible `v1` RO) y Kiwix opcional |
| `v1.2.0` | `5.42 MiB` (`5.69 MB`) / `3.04 MiB` (`3.19 MB`) | `1,196 ms` *(con SQLite RO + `nvidia-smi`)* | `7.81 MiB` / `21.27 MiB` *(con DB activa)* | `1.14 ms` *(promedio 3 corridas)* | Modo Servidor LAN (PIN + QR SVG + cola `Semaphore`), visor PDF `#page=X` y exportar `.md` |
| `v1.1.0` | `4.63 MiB` (`4.85 MB`) / `2.98 MiB` (`3.13 MB`) | `1,196 ms` *(con SQLite RO + `nvidia-smi`)* | `7.81 MiB` / `21.27 MiB` *(con DB activa)* | `1.14 ms` *(promedio 3 corridas)* | Catálogo multi-modelo, hot-swap, streaming SSE y telemetría |
| `v1.0.0` | `4.58 MiB` (`4.81 MB`) / `2.98 MiB` (`3.13 MB`) | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` | Esquema SQLite `v1` congelado + soporte USB Read-Only |
| `v0.3.0` | `4.58 MiB` (`4.80 MB`) / `2.98 MiB` (`3.12 MB`) | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` | `usb-builder` (`CHECKSUMS.sha256`) + Release CI |
| `v0.2.0` | `4.58 MiB` (`4.80 MB`) / *(stub)* | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` *(2.18 / 0.71 / 0.52 ms)* | Motor RAG `FTS5` + UI dual sin IA |
| `v0.1.0` | `2.86 MiB` (`3.00 MB`) / *(stub)* | `1,023 ms` | `7.58 MiB` / `17.40 MiB` | N/A | MVP `hw-probe` + `tier-selector` + `launcher` |

---

## Verificación de Calidad (Desarrollo)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

---

## Documentación Adicional

- [Portada en Inglés (`README.md`)](../README.md)
- [Documento de Entrega (`HANDOFF.md`)](./HANDOFF.md)
- [Plantilla de Catálogo Multi-Modelo (`catalog.example.toml`)](./catalog.example.toml)
- [Catálogo Maestro Multi-Engine (`catalog.master.toml`)](./catalog.master.toml)
- [Plantilla de Manifiesto USB (`manifest.example.toml`)](./manifest.example.toml)
- [Hoja de Ruta (`ROADMAP.md`)](./ROADMAP.md)
- [Decisiones de Diseño (`IDEAS.md`)](./IDEAS.md)
- [Registro de Cambios (`CHANGELOG.md`)](../CHANGELOG.md)
- [Gobernanza y Reglas del Proyecto (`AGENTS.md`)](../AGENTS.md)
- [Política Offline y Anti-Alucinación (`.agents/rules/00-offline-strict.md`)](../.agents/rules/00-offline-strict.md)
- [Guía de Contribución (`CONTRIBUTING.md`)](../CONTRIBUTING.md)
- [Política de Seguridad (`SECURITY.md`)](../SECURITY.md)

## Licencia

Distribuido bajo la licencia **Apache License 2.0**. Consultá [`LICENSE`](../LICENSE) y [`THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md) para más detalles.
