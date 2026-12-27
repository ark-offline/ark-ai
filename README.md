<img src="docs/assets/logo.svg" alt="Ark" width="64" />

# `ark-ai` (`v1.7.1`)

**English** | **[Español](docs/README.es.md)**

[![CI](https://github.com/ark-offline/ark-ai/actions/workflows/ci.yml/badge.svg)](.github/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)
[![Rust: Edition 2024](https://img.shields.io/badge/Rust-Edition_2024-orange.svg)](Cargo.toml)
[![Version: 1.7.1](https://img.shields.io/badge/version-1.7.1-success.svg)](CHANGELOG.md)

> **100 % air-gapped, double-click ready, read-only USB AI & offline knowledge vault written in pure Rust.**
> Runs zero-install from removable media with `0 %` external network traffic at runtime (`127.0.0.1` loopback), unified Ark fox identity, **Spectre Mode** (zero-trace incognito with instant RAM purge & `no-store` headers), **English default + live `EN / ES` switcher**, modern AI chat controls (edit, regenerate, stop, copy, rename/export), native `egui` desktop GUI in `usb-builder` (with `--web` fallback & static `musl` Linux build), hybrid + ephemeral RAM SQLite RAG, multi-engine inference, and single-file `.pmtiles` offline maps.

---

## Screenshots

| Native USB Builder (`egui` / `glow`) | Launcher Chat + Hybrid RAG |
| :---: | :---: |
| ![Ark USB Builder native desktop window](docs/assets/screenshots/wizard-native.png) | ![Ark Launcher chat with verified RAG citations](docs/assets/screenshots/launcher-chat-rag.png) |
| **Offline Maps (`.pmtiles` v3)** | **Agents / API & Hardware Diagnostics** |
| ![Ark offline PMTiles map viewer](docs/assets/screenshots/launcher-maps.png) | ![Ark local OpenAI API and hardware panel](docs/assets/screenshots/launcher-agents-hw.png) |

---

## Zero-CLI Double-Click Flow (`v1.7.1`)

- **Create a USB (`usb-builder`):** Double-click `usb-builder.exe` (or run `./usb-builder` / `usb-builder ui`) to open the **native Rust desktop window** (`eframe`/`egui` with `glow` OpenGL + `rfd` native dialogs & Drag & Drop) on Windows 7/10/11 and macOS, featuring a 4-step dark minimalist flow (**Profile**, **Content**, **USB Target**, **Build**) with an `EN / ES` toggle. Pass `usb-builder ui --web` (or run the static `linux-x86_64-musl` binary) to use the embedded `std::net` Web Wizard on `127.0.0.1:8090`. Existing CLI commands (`init`, `index`, `pack`, `verify`) remain intact.
- **Launch Ark (`launcher`):** Double-click `launcher.exe` (or `./launcher`) to auto-probe hardware, start local services on `127.0.0.1`, and automatically open the web console in your default browser. Toggle **Spectre Mode** in the top bar for zero browser-storage writes and immediate DOM + `:memory:` RAG purge. Pass `--no-open` (or `--no-browser`) for headless environments.

---

## Verified Binary Footprint (`v1.7.1` `--release` `+crt-static`, Windows x86_64)

| Metric | Measured Result (`v1.7.1`) | Scope & Notes |
| :--- | :--- | :--- |
| **`launcher.exe` (`--release`)** | **`6.89 MiB`** (`7.23 MB`) | Static CRT, unified fox SVG/ICO, Spectre Mode, `EN / ES` i18n, chat actions, RAG, PMTiles |
| **`usb-builder.exe` (`--release --features native-gui`)** | **`7.83 MiB`** (`8.21 MB`) | Static CRT, native `egui` + `glow` OpenGL + `rfd` dialogs + Drag & Drop + Web Wizard fallback |
| **Workspace Test Suite** | **`92 / 92` passing** (`0` failed, `0` ignored) | `hw-probe` (7), `launcher` (40), `rag-engine` (12), `tier-selector` (12), `usb-builder` (21) on Windows x86_64 |
| **Production Safety Audit** | **`0` `.unwrap()` / `.expect()` / `panic!()`** | Verified across non-test code in all 5 workspace crates; `clippy --all-targets -- -D warnings` clean |
| **Windows Native Icon** | **`docs/assets/ark.ico`** (`34.5 KiB`, 5 frames) | Embedded via `build.rs` + `rc.exe` (`16/32/48/64` DIB + `256` PNG), Win7/10/11 compatible |

<details>
<summary>Historical Empirical Benchmarks (<code>v0.1.0</code> – <code>v1.5.0</code> on Windows x86_64 host)</summary>

Measured on Windows x86_64 (`rustc 1.99.1`, **AMD Ryzen 5 5600G** `6C/12T` `AVX2` + **AMD Radeon Graphics**, **16,174 MB RAM**, **NVIDIA GeForce GTX 1650 `4,096 MB` VRAM**):

| Version | Release Binaries (`launcher` / `usb-builder`) | Cold Start to HTTP 200 | Idle RAM (`Private` / `Working Set`) | `GET /api/search` Latency |
| :---: | :---: | :---: | :---: | :---: |
| `v1.5.0` | `6.74 MiB` / `3.16 MiB` | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` |
| `v1.4.1` | `5.72 MiB` / `3.10 MiB` | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` |
| `v1.3.0` | `5.59 MiB` / `3.06 MiB` | `1,196 ms` *(SQLite RO + DXGI + `nvidia-smi`)* | `7.81 MiB` / `21.27 MiB` *(with DB)* | `1.14 ms` *(3-run average)* |
| `v1.2.0` | `5.42 MiB` / `3.04 MiB` | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` |
| `v1.1.0` | `4.63 MiB` / `2.98 MiB` | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` |
| `v1.0.0` | `4.58 MiB` / `2.98 MiB` | `1,196 ms` | `7.81 MiB` / `21.27 MiB` | `1.14 ms` |
| `v0.1.0` | `2.86 MiB` / *(stub)* | `1,023 ms` | `7.58 MiB` / `17.40 MiB` | N/A |

</details>

---

## Key Capabilities (`v1.0.0` → `v1.7.1`)

- **Unified Fox Identity, Spectre Mode, i18n & Modern Chat (`v1.7.1`, [`packages/launcher`](packages/launcher), [`packages/usb-builder`](packages/usb-builder)):**
  - Unified geometric Ark fox mark across `launcher` empty state, inline favicon / `/favicon.ico`, Windows `.exe` icons, and `usb-builder`'s native `egui` title bar.
  - **Spectre Mode (Zero-Trace Incognito):** Toggle in `launcher`'s top bar disables all `localStorage`/`sessionStorage` writes, adds a **Purge / Clear** action, enforces `Cache-Control: no-store, no-cache, must-revalidate` + `Pragma: no-cache` on `/api/chat*` and `/api/session/*`, and wipes DOM/input/`:memory:` RAM on toggle off, new chat, or tab close (`beforeunload`/`pagehide` -> `POST /api/session/clear`).
  - **English Default + Live `EN / ES` Switcher:** Instant zero-reload toggle in both `launcher` and `usb-builder` (native `egui` window and `--web` Web Wizard).
  - **Modern Chat Actions:** Inline user message **Edit & Resend**, **Regenerate** last assistant turn, **Stop** streaming SSE (`AbortController`), per-message **Copy** + Markdown **Copy code** buttons, and sidebar **Rename / Export `.md` / Delete** (outside Spectre Mode).

- **Hardware Auto-Probe & Anti-OOM Tiering ([`core/hw-probe`](core/hw-probe), [`core/tier-selector`](core/tier-selector)):**
  Detects RAM, physical/logical CPU cores, AVX2/AVX-512 flags, Vulkan availability, NVIDIA GPUs (`nvidia-smi`), and AMD/Intel GPUs natively via Win32 `DXGI` on Windows and `/sys/class/drm` (`sysfs`) on Linux. Selects compute backend (`cuda`, `vulkan`, `cpu-avx2`, `cpu-generic`, `bitnet`), thread count (`-t`), safe GPU layer offload (`-ngl`), and context size (`-c`) to prevent out-of-memory crashes, marking models as `Optimal`, `Partial`, or `Incompatible`.
- **Multi-Engine, OpenAI-Compatible Local API & IDE Connect Panel ([`packages/launcher`](packages/launcher)):**
  Supports per-model engine routing (`llama-cpp` and `strata`) via `models/catalog.toml`, resolves portable binaries under `engines/<engine>/` with full backwards compatibility for `engines/<backend>/llama-server[.exe]`, exposes engine badges and binary availability in `GET /api/models`, and supports live model hot-swap (`POST /api/models/switch`). Exposes `GET /v1/models` and transparent `POST /v1/chat/completions` (JSON and `"stream": true` SSE) bound to `127.0.0.1:8081`, serialized by a `tokio::sync::Semaphore`, paired with a 1-click **Connect Agents & IDEs** panel (Cline, Continue, OpenCode, `curl`) and a read-only **Local Benchmark** (`POST /api/benchmark` measuring sequential USB MB/s and hybrid RAG latency in ms).
- **Hybrid Offline RAG (`SCHEMA_VERSION = 2`) + Ephemeral RAM Session RAG ([`core/rag-engine`](core/rag-engine)):**
  Indexes `.pdf` (page-by-page via `lopdf`), `.md`, and `.txt` manuals into `knowledge.sqlite` using statically linked SQLite (`bundled`) with `FTS5` (`BM25` + Spanish diacritic folding) and deterministic 256-dimension L2-normalized local embeddings fused via Reciprocal Rank Fusion (`RRF`). Opened via `SQLITE_OPEN_READ_ONLY`, and seamlessly merged at query time with an **ephemeral `:memory:` SQLite index** (`POST /api/session/upload` & Drag & Drop up to `25 MiB` per file, `0` USB writes) marking session sources as `[Sesión] [File.pdf - pág. X]`.
- **Single-File Offline Maps (`.pmtiles` HTTP `Range` + Pure-JS Viewer):**
  Auto-discovers `<usb>/maps/*.pmtiles` (`GET /api/maps`) and streams byte ranges directly from read-only media in `64 KiB` chunks (`GET` / `HEAD /api/maps/{*filename}`, RFC 9110 `Accept-Ranges: bytes`, `206 Partial Content`, `416 Range Not Satisfiable`) without loading full archives into RAM. Includes a zero-dependency **PMTiles v3** reader & interactive pan/zoom `<canvas>` viewer (`DecompressionStream('gzip')`, Hilbert curve tile indexing, raster `PNG`/`JPEG`/`WebP`/`AVIF` rendering, and `MVT` vector grid/coverage inspector).
- **Multimodal Vision & Tactical Personas:**
  Validates optional `mmproj = "<file.gguf>"` projectors strictly inside `models/` (degrading cleanly to text-only with a warning if missing, and filtering `mmproj-*.gguf` out of LLM listings). Accepts `image_data_url` (`data:image/`, up to `5 MiB`) on `/api/chat` and `/api/chat/stream` formatted as OpenAI multimodal user turns, paired with a 100 % client-side **Attach image** control (`FileReader.readAsDataURL`) in the embedded web UI ([`packages/launcher/assets/index.html`](packages/launcher/assets/index.html)). Includes 4 offline prompt profiles: `Documental (RAG)` (`strict_rag`), `Técnico y Código` (`code_engineer`), `Consulta Médica` (`field_medical`), and `Asistente Libre` (`free_technical`).
- **Air-Gapped LAN Server & QR Pairing:**
  Opt-in `--lan` binds the web console to `0.0.0.0:<port>` while keeping inference backends strictly isolated on `127.0.0.1:8081`. Generates a uniform 6-digit PIN via `getrandom` (or `--pin`, with `--no-auth` opt-out), enforces constant-time session cookies via `lan_pin_auth_middleware` for non-loopback peers, renders an offline SVG QR code (`qrcode`), and queues concurrent LAN inference requests via `Semaphore` with SSE queue-position events.
- **Curated USB Presets & Optional Isolated Plugins ([`packages/usb-builder`](packages/usb-builder)):**
  - **Curated Workspace Presets (`usb-builder init`):** Scaffolds clean offline staging trees (`docs/`, `models/`, `engines/`, `maps/`, `zim/`), preconfigured `manifest.toml` + `models/catalog.toml`, and `README_USB.txt` for `dev`, `survival`, and `medical` profiles with `0 %` network downloads.
  - **Kiwix (`.zim`):** Auto-discovers `plugins/kiwix/kiwix-serve[.exe]` and `biblioteca/zim/*.zim`, supervises `kiwix-serve` on `127.0.0.1:8082`, and proxies `/api/kiwix/{*path}` behind LAN PIN auth.
  - **Tor Portable (`plugins/tor/`, opt-in isolated):** Packaged only when configured (`tor_dir` / `tor_bin` + `tor_sha256`) with separate launcher scripts (`INICIAR_TOR_PORTABLE_WINDOWS.bat` / `iniciar_tor_portable_linux.sh`) that explicitly warn network connectivity is required and operates completely outside `ark-ai`'s offline core.
  - **Android Sideloading (`apps/android/`):** Copies offline `.apk` packages (e.g. `PrivateLM.apk`) into `apps/android/` and records/verifies their digests in `CHECKSUMS.sha256`.

---

## Portable USB Layout

```text
<usb-root>/
├── launcher(.exe)                        # Portable orchestrator (Web UI, RAG, Multi-Engine, Vision, OpenAI API, LAN)
├── INICIAR_WINDOWS.bat                   # Local 127.0.0.1 Windows launcher (%~dp0launcher.exe)
├── iniciar_linux.sh                      # Local 127.0.0.1 Linux launcher (+x)
├── INICIAR_SERVIDOR_LAN_WINDOWS.bat      # LAN Server mode launcher (--lan) for Windows
├── iniciar_servidor_lan_linux.sh         # LAN Server mode launcher (--lan, +x) for Linux
├── INICIAR_TOR_PORTABLE_WINDOWS.bat      # (Optional opt-in) Isolated Tor launcher with network warning
├── iniciar_tor_portable_linux.sh         # (Optional opt-in) Isolated Tor launcher with network warning (+x)
├── CHECKSUMS.sha256                      # SHA-256 manifest verified by `usb-builder verify` and `sha256sum -c`
├── rag/
│   └── knowledge.sqlite                  # SQLite FTS5 + 256-dim vector index (SCHEMA_VERSION = 2, v1 RO compatible)
├── biblioteca/                           # Raw source manuals (.pdf, .md, .txt) + optional .zim archives
│   └── zim/                              # (Optional) *.zim encyclopedias served via /api/kiwix/
├── maps/                                 # (Optional) Single-file *.pmtiles v3 offline maps served via HTTP Range
├── apps/
│   └── android/                          # (Optional) Offline APKs for sideloading (e.g. PrivateLM.apk)
├── plugins/
│   ├── kiwix/kiwix-serve(.exe)           # (Optional) Offline ZIM server on 127.0.0.1:8082
│   └── tor/                              # (Optional opt-in) Isolated Tor Portable outside offline core
├── engines/
│   ├── <cuda|vulkan|cpu-avx2|cpu-generic|bitnet>/llama-server(.exe)
│   └── strata/strata(.exe)               # (Optional) Alternative OpenAI-compatible local engine
└── models/
    ├── catalog.toml                      # Multi-model metadata (`engine`, `mmproj`, `abliterated`, RAM/VRAM)
    ├── *.gguf                            # Quantized model weights
    └── mmproj-*.gguf                     # (Optional) Multimodal vision projector
```

---

## Platform Compatibility & Release Artifacts

Official GitHub Releases ([`.github/workflows/release.yml`](.github/workflows/release.yml)) build self-contained portable archives verified in `SHA256SUMS.txt`:

| Platform / OS | Target Triple | Release Archive | Linkage & Portability Notes |
| :--- | :--- | :--- | :--- |
| **Linux** *(Ubuntu, Debian, Arch, Tails, Qubes OS)* | `x86_64-unknown-linux-musl` | `ark-ai-<tag>-linux-x86_64-musl.tar.gz` | 100 % static `musl` + bundled SQLite (`0` host `glibc` or `libsqlite3.so` dependencies) |
| **macOS Apple Silicon** *(M1 / M2 / M3 / M4)* | `aarch64-apple-darwin` | `ark-ai-<tag>-macos-aarch64.tar.gz` | macOS 11.0+; auto-discovers `engines/metal/llama-server` or `engines/llama-cpp/llama-server` |
| **macOS Intel** | `x86_64-apple-darwin` | `ark-ai-<tag>-macos-x86_64.tar.gz` | macOS 10.15+ |
| **Windows 10 / 11** *(64-bit)* | `x86_64-pc-windows-msvc` | `ark-ai-<tag>-windows-x86_64.zip` | Static CRT (`+crt-static`, no VC++ Redistributable required) + Win32 DXGI 1.1 GPU probe |
| **Windows 7 SP1 Legacy** *(64-bit)* | `x86_64-win7-windows-msvc` | `ark-ai-<tag>-windows7-legacy-x86_64.zip` | Dedicated NT `6.1` build (`-Z build-std=std` + `+crt-static`, zero Win8+ `ProcessPrng`/`WaitOnAddress` imports) |

### Platform Execution Notes

- **macOS (Gatekeeper quarantine removal on unsigned portable binaries):**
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
  - **Tails:** Store and launch the bundle from `/home/amnesia/Persistent/ark-ai` (or an external `ext4`/`exFAT` USB mounted with `exec`; if mounted `noexec`, copy `launcher` to `/tmp` or mount with `exec`) and open `http://127.0.0.1:8080` (ensure loopback is bypassed if using Tor Browser's proxy settings, or pass `--no-browser` and use an offline local viewer).
  - **Qubes OS:** Attach the USB block device to a **networkless AppVM** (`netvm = none`, zero external network interface attached) and run `./launcher` completely air-gapped at the hypervisor level.

---

## Quick Start (Build & USB Packaging)

### Run `launcher` from source

```bash
# Local isolated mode (opens http://127.0.0.1:8080)
cargo run --release -p launcher

# Collaborative offline LAN mode (generates 6-digit PIN + offline SVG QR code)
cargo run --release -p launcher -- --lan

# Headless / custom port (suppress browser auto-open)
cargo run --release -p launcher -- --no-open --port 8089
```

### Build & Verify a Portable USB Bundle (`usb-builder`)

```bash
# Double-click usb-builder.exe OR launch the local 4-step Web Wizard from terminal
cargo run --release -p usb-builder -- ui

# 0. List curated offline USB presets (`dev`, `survival`, `medical`) and initialize a clean staging directory
cargo run --release -p usb-builder -- init --list-presets
cargo run --release -p usb-builder -- init --preset survival --out ./staging-survival

# 1. Index raw manuals (.pdf, .md, .txt) into hybrid SQLite (SCHEMA_VERSION = 2)
cargo run --release -p usb-builder -- index \
  --biblioteca ./biblioteca \
  --db ./rag/knowledge.sqlite

# 2. Assemble and SHA-256 checksum a complete USB bundle from manifest.toml
cargo run --release -p usb-builder -- pack \
  --manifest docs/manifest.example.toml \
  --out ./dist/ark-ai-usb

# 3. Verify every packaged file's SHA-256 digest and SQLite FTS5 integrity (works read-only)
cargo run --release -p usb-builder -- verify \
  --dir ./dist/ark-ai-usb
```

### Quality Checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

---

## Master Model Catalog ([`docs/catalog.master.toml`](docs/catalog.master.toml))

[`docs/catalog.master.toml`](docs/catalog.master.toml) provides a multi-engine reference catalog organized by hardware tier and USB drive capacity (`16 GB`, `32 GB`, `64 GB`, `128 GB`). Copy or subset it to `<usb>/models/catalog.toml`:

| Tier / USB Size | Model (`display_name`) | Engine | Vision / Abliterated |
| :--- | :--- | :--- | :--- |
| **Tier 1 · 16 GB** | `Qwen 3.8 Flash Next SC117` | `strata` | Abliterated |
| **Tier 1 · 16 GB** | `Nemotron 3.5 Bolt` | `llama-cpp` | Standard |
| **Tier 2 · 32 GB** | `Llama 3.1 8B Instruct` | `llama-cpp` | Abliterated |
| **Tier 2 · 32 GB** | `Qwen3-VL 8B Instruct` | `llama-cpp` | Vision (`mmproj`) + Abliterated |
| **Tier 3 · 64 GB** | `Gemma 4 12B IT` | `llama-cpp` | Heretic (Abliterated) |
| **Tier 3 · 64 GB** | `GLM 4.7 Flash` | `llama-cpp` | Heretic (MoE) |
| **Tier 4 · 128 GB** | `Qwen 3.8 27B` | `llama-cpp` | Uncensored |
| **Tier 4 · 128 GB** | `Qwen 3.6 35B MoE` | `llama-cpp` | Abliterated |

---

## Security & Anti-Hallucination Guarantees

Runtime behavior and RAG prompts are governed by [`AGENTS.md`](AGENTS.md) and [`.agents/rules/00-offline-strict.md`](.agents/rules/00-offline-strict.md):

1. **Zero External Network in Runtime:** No outbound sockets, CDNs, remote fonts, auto-updaters, or telemetry. All embedded web assets (`packages/launcher/assets/index.html`) are verified by unit tests to contain zero `http://`, `https://`, or CDN references.
2. **Host Zero-Install & Read-Only Safety:** Runs directly from removable drives without registry edits, administrator privileges, or host SQLite libraries, opening `knowledge.sqlite` strictly read-only.
3. **Path Traversal Protection:** Model filenames, `mmproj` projectors, `engine` identifiers, `biblioteca/` document routes, and `CHECKSUMS.sha256` entries reject `..`, path separators, drive prefixes, and symlink escapes.
4. **Epistemological Guardrails (`strict_rag` & `field_medical`):** System prompts prohibit fabricating critical dosages, chemical ratios, electrical specs, or procedures, enforce exact `[File.pdf - pág. X]` citations, and instruct the model to state explicitly when evidence is absent in the local library.

---

## Documentation

- [Spanish Documentation (`docs/README.es.md`)](docs/README.es.md)
- [Changelog (`CHANGELOG.md`)](CHANGELOG.md)
- [Roadmap (`docs/ROADMAP.md`)](docs/ROADMAP.md)
- [Architecture Handoff (`docs/HANDOFF.md`)](docs/HANDOFF.md)
- [Architectural Decisions (`docs/IDEAS.md`)](docs/IDEAS.md)
- [USB Manifest Template (`docs/manifest.example.toml`)](docs/manifest.example.toml)
- [Basic Catalog Template (`docs/catalog.example.toml`)](docs/catalog.example.toml)
- [Master Multi-Engine Catalog (`docs/catalog.master.toml`)](docs/catalog.master.toml)
- [Contributing (`CONTRIBUTING.md`)](CONTRIBUTING.md)
- [Security Policy (`SECURITY.md`)](SECURITY.md)

## License

Licensed under the **Apache License 2.0**. See [`LICENSE`](LICENSE) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) for details.
