//! Generador 100 % offline de espacios de trabajo USB preconfigurados (`usb-builder init`).
//! No realiza descargas automáticas ni abre conexiones de red.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Perfiles curados disponibles para `usb-builder init --preset <dev|survival|medical>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsbPreset {
    Dev,
    Survival,
    Medical,
}

/// Resultado de ejecutar `usb-builder init --preset <...> --out <dir>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitReport {
    pub preset: UsbPreset,
    pub out_dir: PathBuf,
    pub manifest_path: PathBuf,
    pub catalog_path: PathBuf,
    pub readme_path: PathBuf,
}

impl UsbPreset {
    /// Todos los perfiles soportados en orden canónico.
    pub const ALL: [Self; 3] = [Self::Dev, Self::Survival, Self::Medical];

    /// Parsea el nombre del preset (`dev`, `survival`, `medical`).
    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "dev" => Ok(Self::Dev),
            "survival" => Ok(Self::Survival),
            "medical" => Ok(Self::Medical),
            other => bail!(
                "Preset inválido `{other}`. Valores permitidos: `dev`, `survival`, `medical` (usá `usb-builder init --list-presets` para ver detalles)."
            ),
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Dev => "dev",
            Self::Survival => "survival",
            Self::Medical => "medical",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Dev => "Estación de Desarrollo, Ingeniería y Sistemas Air-Gapped",
            Self::Survival => "Resiliencia Civil, Campo y Comunicaciones Offline",
            Self::Medical => "Triaje, Primeros Auxilios y Consulta Sanitaria Rural",
        }
    }

    pub fn recommended_usb_size(self) -> &'static str {
        match self {
            Self::Dev => "32 GB – 64 GB (USB 3.1 / SSD externo)",
            Self::Survival => "32 GB – 64 GB (USB rugerizado con switch de solo lectura opcional)",
            Self::Medical => "32 GB – 64 GB (USB 3.0+ con verificación SHA-256 previa a terreno)",
        }
    }

    pub fn default_persona(self) -> &'static str {
        match self {
            Self::Dev => "code_engineer (Técnico y Código) + API local /v1 para IDEs",
            Self::Survival => "strict_rag (Documental RAG con citas [Archivo.pdf - pág. X])",
            Self::Medical => {
                "field_medical (Consulta Médica con citas estrictas y límites diagnósticos)"
            }
        }
    }

    pub fn recommended_docs(self) -> &'static [&'static str] {
        match self {
            Self::Dev => &[
                "Manuales de referencia Rust, C, Python, POSIX Shell y PowerShell (.md / .pdf).",
                "RFCs esenciales de redes TCP/IP, DNS, HTTP/1.1 (RFC 9110) y criptografía aplicada.",
                "Runbooks de diagnóstico Linux/Windows, recuperación de sistemas de archivos y backups.",
            ],
            Self::Survival => &[
                "Protocolos verificados de potabilización, filtrado y desinfección solar de agua (OMS / SODIS).",
                "Manuales de dimensionamiento y mantenimiento fotovoltaico aislado (12V / 24V, baterías LiFePO4/AGM).",
                "Guías de radiocomunicaciones VHF/UHF/HF, plan de frecuencias de emergencia y lectura cartográfica UTM.",
            ],
            Self::Medical => &[
                "Guías clínicas oficiales de atención primaria, triaje y trauma prehospitalario (.pdf multipágina).",
                "Vademécum / lista modelo OMS de medicamentos esenciales con posología verificada por página.",
                "Protocolos de higiene, hidratación oral, control de infecciones y saneamiento hídrico rural.",
            ],
        }
    }

    pub fn recommended_models(self) -> &'static [&'static str] {
        match self {
            Self::Dev => &[
                "llama-3.1-8b-instruct-abliterated-q4_k_m.gguf (motor llama-cpp · Tier 2 · 8 GB RAM / 6 GB VRAM).",
                "glm-4.7-flash-heretic-q4_k_m.gguf (motor llama-cpp · Tier 3 MoE · codificación rápida en estaciones >= 16 GB RAM).",
                "nemotron-3.5-bolt-q4_k_m.gguf (motor llama-cpp · Tier 1 · fallback liviano en laptops sin GPU dedicada).",
            ],
            Self::Survival => &[
                "qwen3.8-flash-next-sc117-q4_k_m.gguf (motor strata · Tier 1 · bajo consumo energético en campo).",
                "nemotron-3.5-bolt-q4_k_m.gguf (motor llama-cpp · Tier 1 · compatible con CPUs modestas).",
                "qwen3-vl-8b-instruct-abliterated-q4_k_m.gguf + mmproj-qwen3-vl-8b-instruct-f16.gguf (visión multimodal offline).",
            ],
            Self::Medical => &[
                "llama-3.1-8b-instruct-abliterated-q4_k_m.gguf (motor llama-cpp · Tier 2 · síntesis documental precisa con RAG).",
                "qwen3-vl-8b-instruct-abliterated-q4_k_m.gguf + mmproj-qwen3-vl-8b-instruct-f16.gguf (apoyo visual documental).",
                "nemotron-3.5-bolt-q4_k_m.gguf (motor llama-cpp · Tier 1 · equipos portátiles antiguos sin GPU).",
            ],
        }
    }

    pub fn recommended_maps(self) -> &'static [&'static str] {
        match self {
            Self::Dev => &[
                "world-overview.pmtiles (mapa base global liviano z0-z8 para referencia geográfica offline).",
            ],
            Self::Survival => &[
                "region-topo.pmtiles (cartografía regional OpenStreetMap PMTiles v3 z0-z15 con rutas, cursos de agua y cotas).",
            ],
            Self::Medical => &[
                "salud-regional.pmtiles (mapa regional PMTiles v3 con red vial, hospitales, puestos sanitarios y helipuertos).",
            ],
        }
    }

    pub fn recommended_zims(self) -> &'static [&'static str] {
        match self {
            Self::Dev => &[
                "archwiki_en_all_maxi.zim o debian_es_all.zim + stackoverflow_es.zim (servidos vía kiwix-serve).",
            ],
            Self::Survival => &[
                "wikipedia_es_all_nopic.zim + wikibooks_es_all_maxi.zim + ifixit_es_all.zim (servidos vía kiwix-serve).",
            ],
            Self::Medical => &[
                "wikipedia_es_medicine_maxi.zim (WikiMed en español) o wikipedia_en_medicine_maxi.zim (vía kiwix-serve).",
            ],
        }
    }
}

/// Formatea en texto plano la tabla descriptiva de `usb-builder init --list-presets`.
pub fn format_presets_listing() -> String {
    let mut out = String::from(
        "Perfiles curados disponibles en `usb-builder init` (100 % offline, 0 descargas automáticas):\n",
    );

    for preset in UsbPreset::ALL {
        out.push_str(
            "\n------------------------------------------------------------------------------\n",
        );
        out.push_str(&format!("Preset: {} — {}\n", preset.slug(), preset.title()));
        out.push_str(&format!(
            "  USB sugerido : {}\n",
            preset.recommended_usb_size()
        ));
        out.push_str(&format!("  Persona base : {}\n", preset.default_persona()));
        out.push_str("  Documentos   : ");
        out.push_str(preset.recommended_docs().first().copied().unwrap_or(""));
        out.push('\n');
        out.push_str("  Modelos GGUF : ");
        out.push_str(preset.recommended_models().first().copied().unwrap_or(""));
        out.push('\n');
        out.push_str("  Mapas PMTiles: ");
        out.push_str(preset.recommended_maps().first().copied().unwrap_or(""));
        out.push('\n');
        out.push_str("  Archivos ZIM : ");
        out.push_str(preset.recommended_zims().first().copied().unwrap_or(""));
        out.push('\n');
    }

    out.push_str(
        "\nEjemplo de uso:\n  usb-builder init --preset survival --out ./staging-survival\n",
    );
    out
}

/// Crea la estructura limpia de directorios (`docs/`, `models/`, `engines/`, `maps/`, `zim/`)
/// junto con `manifest.toml`, `models/catalog.toml` y `README_USB.txt` para el perfil elegido.
pub fn run_init_preset(preset: UsbPreset, out_dir: &Path) -> Result<InitReport> {
    if out_dir.exists() && !out_dir.is_dir() {
        bail!(
            "La ruta de salida `{}` ya existe y no es un directorio",
            out_dir.display()
        );
    }

    let manifest_path = out_dir.join("manifest.toml");
    if manifest_path.exists() {
        bail!(
            "Ya existe un `manifest.toml` en `{}`; elegí otro directorio `--out` para no sobrescribir tu configuración",
            out_dir.display()
        );
    }

    for sub in ["docs", "models", "engines", "maps", "zim"] {
        let dir_path = out_dir.join(sub);
        fs::create_dir_all(&dir_path)
            .with_context(|| format!("No se pudo crear el directorio `{}`", dir_path.display()))?;
    }

    let catalog_path = out_dir.join("models").join("catalog.toml");
    let catalog_content = render_preset_catalog_toml(preset);
    fs::write(&catalog_path, catalog_content.as_bytes())
        .with_context(|| format!("No se pudo escribir `{}`", catalog_path.display()))?;

    let manifest_content = render_preset_manifest_toml(preset);
    fs::write(&manifest_path, manifest_content.as_bytes())
        .with_context(|| format!("No se pudo escribir `{}`", manifest_path.display()))?;

    let readme_path = out_dir.join("README_USB.txt");
    let readme_content = render_preset_readme_txt(preset);
    fs::write(&readme_path, readme_content.as_bytes())
        .with_context(|| format!("No se pudo escribir `{}`", readme_path.display()))?;

    Ok(InitReport {
        preset,
        out_dir: out_dir.to_path_buf(),
        manifest_path,
        catalog_path,
        readme_path,
    })
}

fn default_launcher_filename() -> &'static str {
    if cfg!(target_os = "windows") {
        "launcher.exe"
    } else {
        "launcher"
    }
}

fn render_preset_manifest_toml(preset: UsbPreset) -> String {
    let launcher_name = default_launcher_filename();
    let slug = preset.slug();
    let title = preset.title();

    let (primary_model_file, primary_model_comment) = match preset {
        UsbPreset::Dev => (
            "llama-3.1-8b-instruct-abliterated-q4_k_m.gguf",
            "Modelo recomendado para programación, debugging y conexión con Cline / Continue / OpenCode",
        ),
        UsbPreset::Survival => (
            "nemotron-3.5-bolt-q4_k_m.gguf",
            "Modelo liviano Tier 1 para máxima autonomía energética y consulta RAG en campo",
        ),
        UsbPreset::Medical => (
            "llama-3.1-8b-instruct-abliterated-q4_k_m.gguf",
            "Modelo Tier 2 para síntesis clínica documental con citación estricta [Archivo.pdf - pág. X]",
        ),
    };

    format!(
        "\
# ==============================================================================
# Manifiesto USB Preconfigurado — ark-ai v{version} (Preset: `{slug}`)
# Perfil: {title}
# Generado 100 % offline por `usb-builder init --preset {slug}` (0 descargas de red).
# ==============================================================================
# Pasos para ensamblar tu unidad USB verificada con SHA-256:
#   1. Copiá el binario `{launcher_name}` en este directorio (o ajustá `launcher_bin`).
#   2. Ubicá tus manuales (.pdf, .md, .txt) en `docs/`.
#   3. (Opcional) Ubicá tus mapas `.pmtiles` en `maps/` y tus enciclopedias `.zim` en `zim/`.
#   4. (Opcional) Ubicá motores en `engines/` y modelos `.gguf` en `models/`, y descomentá
#      las secciones `[[engines]]` y `[[models]]` debajo.
#   5. Ejecutá:
#        usb-builder pack --manifest manifest.toml --out <RUTA_DESTINO_USB>
#        usb-builder verify --dir <RUTA_DESTINO_USB>
# ==============================================================================

launcher_bin = \"{launcher_name}\"
biblioteca_dir = \"docs\"
catalog_path = \"models/catalog.toml\"
maps_dir = \"maps\"
zim_dir = \"zim\"

# (Opcional) Servidor portable Kiwix para servir los archivos `.zim` de `zim/`
# kiwix_bin = \"plugins/kiwix/kiwix-serve\"

# ------------------------------------------------------------------------------
# Motores de Inferencia Locales (Descomentar al copiar binarios en `engines/`)
# ------------------------------------------------------------------------------
# [[engines]]
# backend = \"cpu-avx2\"
# source = \"engines/cpu-avx2/llama-server\"

# [[engines]]
# backend = \"vulkan\"
# source = \"engines/vulkan/llama-server\"

# [[engines]]
# backend = \"cuda\"
# source = \"engines/cuda/llama-server\"

# ------------------------------------------------------------------------------
# Modelos Cuantizados `.gguf` (Descomentar al copiar pesos en `models/`)
# {primary_model_comment}
# ------------------------------------------------------------------------------
# [[models]]
# filename = \"{primary_model_file}\"
# source = \"models/{primary_model_file}\"
",
        version = env!("CARGO_PKG_VERSION"),
    )
}

fn render_preset_catalog_toml(preset: UsbPreset) -> String {
    match preset {
        UsbPreset::Dev => "\
# Catálogo curado para preset `dev` (Ingeniería, Código y Agentes Locales /v1)

[[models]]
filename = \"nemotron-3.5-bolt-q4_k_m.gguf\"
display_name = \"Nemotron 3.5 Bolt (4B)\"
family = \"Nemotron\"
engine = \"llama-cpp\"
abliterated = false
specialty = \"Razonamiento ágil y bajo consumo en laptops sin GPU dedicada\"
size_mb = 2650
min_ram_mb = 4608
recommended_vram_mb = 3072

[[models]]
filename = \"llama-3.1-8b-instruct-abliterated-q4_k_m.gguf\"
display_name = \"Llama 3.1 8B Instruct Abliterated\"
family = \"Llama 3.1\"
engine = \"llama-cpp\"
abliterated = true
specialty = \"Programación, scripts POSIX/PowerShell, revisión de código y API /v1\"
size_mb = 4920
min_ram_mb = 7680
recommended_vram_mb = 6144

[[models]]
filename = \"glm-4.7-flash-heretic-q4_k_m.gguf\"
display_name = \"GLM 4.7 Flash Heretic\"
family = \"GLM 4\"
engine = \"llama-cpp\"
abliterated = true
specialty = \"Arquitectura de software, refactorización extensa y agentes locales\"
size_mb = 9400
min_ram_mb = 14336
recommended_vram_mb = 10240
"
        .to_string(),
        UsbPreset::Survival => "\
# Catálogo curado para preset `survival` (Resiliencia Civil, Campo y Visión Offline)

[[models]]
filename = \"qwen3.8-flash-next-sc117-q4_k_m.gguf\"
display_name = \"Qwen 3.8 Flash Next SC117\"
family = \"Qwen 3.8\"
engine = \"strata\"
abliterated = true
specialty = \"Máxima eficiencia energética en campo sobre hardware Tier 1\"
size_mb = 2450
min_ram_mb = 4096
recommended_vram_mb = 3072

[[models]]
filename = \"nemotron-3.5-bolt-q4_k_m.gguf\"
display_name = \"Nemotron 3.5 Bolt (4B)\"
family = \"Nemotron\"
engine = \"llama-cpp\"
abliterated = false
specialty = \"Consulta RAG verificada con bajo uso de memoria en CPUs estándar\"
size_mb = 2650
min_ram_mb = 4608
recommended_vram_mb = 3072

[[models]]
filename = \"qwen3-vl-8b-instruct-abliterated-q4_k_m.gguf\"
display_name = \"Qwen3-VL 8B Instruct Abliterated\"
family = \"Qwen3-VL\"
engine = \"llama-cpp\"
mmproj = \"mmproj-qwen3-vl-8b-instruct-f16.gguf\"
abliterated = true
specialty = \"Inspección visual multimodal offline de diagramas, componentes y mapas\"
size_mb = 5150
min_ram_mb = 8192
recommended_vram_mb = 6144
"
        .to_string(),
        UsbPreset::Medical => "\
# Catálogo curado para preset `medical` (Triaje, Primeros Auxilios y Consulta Sanitaria)

[[models]]
filename = \"nemotron-3.5-bolt-q4_k_m.gguf\"
display_name = \"Nemotron 3.5 Bolt (4B)\"
family = \"Nemotron\"
engine = \"llama-cpp\"
abliterated = false
specialty = \"Consulta rápida de protocolos con citas en equipos portátiles sin GPU\"
size_mb = 2650
min_ram_mb = 4608
recommended_vram_mb = 3072

[[models]]
filename = \"llama-3.1-8b-instruct-abliterated-q4_k_m.gguf\"
display_name = \"Llama 3.1 8B Instruct Abliterated\"
family = \"Llama 3.1\"
engine = \"llama-cpp\"
abliterated = true
specialty = \"Síntesis fiel de guías clínicas locales bajo perfil Consulta Médica\"
size_mb = 4920
min_ram_mb = 7680
recommended_vram_mb = 6144

[[models]]
filename = \"qwen3-vl-8b-instruct-abliterated-q4_k_m.gguf\"
display_name = \"Qwen3-VL 8B Instruct Abliterated\"
family = \"Qwen3-VL\"
engine = \"llama-cpp\"
mmproj = \"mmproj-qwen3-vl-8b-instruct-f16.gguf\"
abliterated = true
specialty = \"Lectura visual de prospectos, tablas impresas y esquemas sanitarios\"
size_mb = 5150
min_ram_mb = 8192
recommended_vram_mb = 6144
"
        .to_string(),
    }
}

fn render_preset_readme_txt(preset: UsbPreset) -> String {
    let mut text = String::new();
    text.push_str(
        "==============================================================================\n",
    );
    text.push_str(&format!(
        "ARK-AI v{} — GUÍA DE ARMADO OFFLINE (PRESET: {})\n",
        env!("CARGO_PKG_VERSION"),
        preset.slug().to_ascii_uppercase()
    ));
    text.push_str(&format!("Perfil: {}\n", preset.title()));
    text.push_str(
        "==============================================================================\n\n",
    );
    text.push_str("NOTA DE SEGURIDAD AIR-GAPPED:\n");
    text.push_str("`ark-ai` opera con 0 % de conexiones externas en tiempo de ejecución y no\n");
    text.push_str("descarga archivos automáticamente. Reuní y verificá tus activos localmente\n");
    text.push_str("dentro de las carpetas creadas antes de ejecutar `usb-builder pack`.\n\n");

    text.push_str(&format!(
        "- Capacidad USB recomendada : {}\n",
        preset.recommended_usb_size()
    ));
    text.push_str(&format!(
        "- Modo / Persona sugerida   : {}\n\n",
        preset.default_persona()
    ));

    text.push_str("1. ESTRUCTURA DE DIRECTORIOS CREADA\n");
    text.push_str("-----------------------------------\n");
    text.push_str(
        "  docs/      -> Manuales verificados (.pdf, .md, .txt) para indexar en SQLite RAG.\n",
    );
    text.push_str(
        "  models/    -> Modelos cuantizados (.gguf), proyectores `mmproj` y `catalog.toml`.\n",
    );
    text.push_str(
        "  engines/   -> Binarios portables `llama-server` (cuda/vulkan/cpu-avx2) o `strata`.\n",
    );
    text.push_str(
        "  maps/      -> Archivos regionales únicos `.pmtiles` (PMTiles v3 raster o MVT).\n",
    );
    text.push_str(
        "  zim/       -> Enciclopedias offline `.zim` para servir junto a `kiwix-serve`.\n\n",
    );

    text.push_str("2. DOCUMENTACIÓN RECOMENDADA (`docs/`)\n");
    text.push_str("--------------------------------------\n");
    for item in preset.recommended_docs() {
        text.push_str(&format!("  * {item}\n"));
    }
    text.push('\n');

    text.push_str("3. MODELOS `.gguf` RECOMENDADOS (`models/`)\n");
    text.push_str("-------------------------------------------\n");
    for item in preset.recommended_models() {
        text.push_str(&format!("  * {item}\n"));
    }
    text.push('\n');

    text.push_str("4. MAPAS OFFLINE `.pmtiles` RECOMENDADOS (`maps/`)\n");
    text.push_str("--------------------------------------------------\n");
    for item in preset.recommended_maps() {
        text.push_str(&format!("  * {item}\n"));
    }
    text.push('\n');

    text.push_str("5. ENCICLOPEDIAS `.zim` RECOMENDADAS (`zim/`)\n");
    text.push_str("---------------------------------------------\n");
    for item in preset.recommended_zims() {
        text.push_str(&format!("  * {item}\n"));
    }
    text.push('\n');

    text.push_str("6. EMPAQUETADO Y VERIFICACIÓN CRIPTOGRÁFICA SHA-256\n");
    text.push_str("---------------------------------------------------\n");
    text.push_str("  usb-builder pack --manifest manifest.toml --out ./dist-usb\n");
    text.push_str("  usb-builder verify --dir ./dist-usb\n");

    text
}
