//! Interfaz nativa de escritorio 100 % en Rust para `usb-builder` (`eframe` + `glow` + `rfd`).
//!
//! La lógica de estado (`GuiAppState`), el decodificador de ícono ICO y los tests unitarios
//! compilan siempre sin dependencias gráficas (headless-safe). El renderizado con `eframe`/`egui`
//! y los diálogos nativos con `rfd` solo se compilan cuando la feature `native-gui` está activa.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::wizard::{
    VolumeInfo, WizardBuildRequest, WizardJobSnapshot, WizardPresetInfo, detect_mounted_volumes,
    find_sibling_launcher, list_wizard_presets,
};

/// Bytes del ícono oficial del zorro de Ark embebidos en el binario (0 % red externa).
#[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
pub const ARK_ICO_BYTES: &[u8] = include_bytes!("../../../docs/assets/ark.ico");

/// Idioma activo en la interfaz nativa de `usb-builder` (`en` por defecto).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
pub enum UiLang {
    #[default]
    En,
    Es,
}

impl UiLang {
    #[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
    pub fn pick<'a>(self, en: &'a str, es: &'a str) -> &'a str {
        match self {
            Self::En => en,
            Self::Es => es,
        }
    }
}

/// Backends soportados para `llama-server` / motores portables.
#[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
pub const ENGINE_BACKENDS: &[(&str, &str, &str)] = &[
    (
        "cpu-avx2",
        "CPU AVX2 (standard compatible)",
        "CPU AVX2 (compatible estándar)",
    ),
    ("cuda", "CUDA (NVIDIA)", "CUDA (NVIDIA)"),
    ("vulkan", "Vulkan (AMD / Intel)", "Vulkan (AMD / Intel)"),
    (
        "cpu-generic",
        "CPU Generic (legacy hardware)",
        "CPU Genérico (equipos antiguos)",
    ),
    ("bitnet", "BitNet", "BitNet"),
];

/// Pasos del asistente visual en 4 etapas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WizardStep {
    Profile = 1,
    Content = 2,
    Destination = 3,
    Build = 4,
}

impl WizardStep {
    #[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
    pub const ALL: [Self; 4] = [Self::Profile, Self::Content, Self::Destination, Self::Build];

    #[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
    pub fn index(self) -> usize {
        self as usize
    }

    #[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
    pub fn label_for(self, lang: UiLang) -> &'static str {
        match (self, lang) {
            (Self::Profile, UiLang::En) => "Profile",
            (Self::Profile, UiLang::Es) => "Perfil",
            (Self::Content, UiLang::En) => "Content",
            (Self::Content, UiLang::Es) => "Contenido",
            (Self::Destination, UiLang::En) => "USB Target",
            (Self::Destination, UiLang::Es) => "Destino USB",
            (Self::Build, UiLang::En) => "Build",
            (Self::Build, UiLang::Es) => "Construir",
        }
    }

    #[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
    pub fn next(self) -> Self {
        match self {
            Self::Profile => Self::Content,
            Self::Content => Self::Destination,
            Self::Destination => Self::Build,
            Self::Build => Self::Build,
        }
    }

    #[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
    pub fn prev(self) -> Self {
        match self {
            Self::Profile => Self::Profile,
            Self::Content => Self::Profile,
            Self::Destination => Self::Content,
            Self::Build => Self::Destination,
        }
    }
}

/// Estado puro del asistente nativo (testeable sin servidor gráfico).
#[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
pub struct GuiAppState {
    pub lang: UiLang,
    pub step: WizardStep,
    pub presets: Vec<WizardPresetInfo>,
    pub selected_preset: String,
    pub docs_text: String,
    pub maps_text: String,
    pub zim_text: String,
    pub model_path: String,
    pub engine_path: String,
    pub engine_backend: String,
    pub launcher_path: String,
    pub volumes: Vec<VolumeInfo>,
    pub dest_dir: String,
    pub drop_feedback: Option<String>,
    pub validation_error: Option<String>,
    pub job: Arc<Mutex<WizardJobSnapshot>>,
}

#[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
impl GuiAppState {
    /// Crea el estado inicial leyendo presets, volúmenes montados y launcher hermano.
    pub fn new() -> Self {
        Self::new_with_data(
            list_wizard_presets(),
            detect_mounted_volumes(),
            find_sibling_launcher(),
        )
    }

    /// Constructor determinista para tests unitarios headless.
    pub fn new_with_data(
        presets: Vec<WizardPresetInfo>,
        volumes: Vec<VolumeInfo>,
        sibling_launcher: Option<String>,
    ) -> Self {
        let default_preset = if presets.iter().any(|p| p.slug == "survival") {
            "survival".to_string()
        } else {
            presets
                .first()
                .map(|p| p.slug.clone())
                .unwrap_or_else(|| "survival".to_string())
        };

        Self {
            lang: UiLang::En,
            step: WizardStep::Profile,
            presets,
            selected_preset: default_preset,
            docs_text: String::new(),
            maps_text: String::new(),
            zim_text: String::new(),
            model_path: String::new(),
            engine_path: String::new(),
            engine_backend: "cpu-avx2".to_string(),
            launcher_path: sibling_launcher.unwrap_or_default(),
            volumes,
            dest_dir: String::new(),
            drop_feedback: None,
            validation_error: None,
            job: Arc::new(Mutex::new(WizardJobSnapshot::default())),
        }
    }

    pub fn set_lang(&mut self, lang: UiLang) {
        self.lang = lang;
    }

    #[cfg(test)]
    pub fn toggle_lang(&mut self) {
        self.lang = match self.lang {
            UiLang::En => UiLang::Es,
            UiLang::Es => UiLang::En,
        };
    }

    pub fn go_to_step(&mut self, step: WizardStep) {
        self.step = step;
    }

    pub fn next_step(&mut self) {
        self.step = self.step.next();
    }

    pub fn prev_step(&mut self) {
        self.step = self.step.prev();
    }

    pub fn select_preset(&mut self, slug: &str) -> bool {
        let normalized = slug.trim().to_ascii_lowercase();
        if self.presets.iter().any(|p| p.slug == normalized) {
            self.selected_preset = normalized;
            true
        } else {
            false
        }
    }

    pub fn active_preset(&self) -> Option<&WizardPresetInfo> {
        self.presets.iter().find(|p| p.slug == self.selected_preset)
    }

    pub fn rescan_volumes(&mut self) {
        self.volumes = detect_mounted_volumes();
        if self.launcher_path.trim().is_empty()
            && let Some(found) = find_sibling_launcher()
        {
            self.launcher_path = found;
        }
    }

    pub fn suggested_volume_dest(vol: &VolumeInfo) -> String {
        let sep = if vol.path.ends_with('\\') || vol.path.ends_with('/') {
            ""
        } else {
            "/"
        };
        format!("{}{sep}ark-ai", vol.path)
    }

    pub fn select_volume(&mut self, vol: &VolumeInfo) {
        self.dest_dir = Self::suggested_volume_dest(vol);
        self.validation_error = None;
    }

    pub fn parse_lines(raw: &str) -> Vec<String> {
        raw.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(ToString::to_string)
            .collect()
    }

    /// Agrega rutas únicas al campo multilínea dado y devuelve cuántas se añadieron.
    pub fn append_paths_to_list(text: &mut String, paths: &[PathBuf]) -> usize {
        let mut existing = Self::parse_lines(text);
        let mut added = 0usize;

        for path in paths {
            let candidate = path.to_string_lossy().trim().to_string();
            if candidate.is_empty() {
                continue;
            }
            if !existing.iter().any(|item| item == &candidate) {
                existing.push(candidate);
                added += 1;
            }
        }

        if added > 0 {
            *text = existing.join("\n");
        }
        added
    }

    /// Clasifica rutas soltadas por Drag & Drop nativo según extensión o nombre de archivo.
    pub fn add_dropped_paths(&mut self, paths: &[PathBuf]) -> usize {
        let mut docs_added = 0usize;
        let mut maps_added = 0usize;
        let mut zim_added = 0usize;
        let mut model_set = 0usize;
        let mut engine_set = 0usize;
        let mut launcher_set = 0usize;

        for path in paths {
            let path_str = path.to_string_lossy().trim().to_string();
            if path_str.is_empty() {
                continue;
            }

            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase());
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.to_ascii_lowercase())
                .unwrap_or_default();

            if matches!(ext.as_deref(), Some("pmtiles")) {
                maps_added +=
                    Self::append_paths_to_list(&mut self.maps_text, std::slice::from_ref(path));
            } else if matches!(ext.as_deref(), Some("zim")) {
                zim_added +=
                    Self::append_paths_to_list(&mut self.zim_text, std::slice::from_ref(path));
            } else if matches!(ext.as_deref(), Some("gguf")) {
                if self.model_path.trim() != path_str {
                    self.model_path = path_str;
                    model_set += 1;
                }
            } else if matches!(
                file_name.as_str(),
                "llama-server" | "llama-server.exe" | "strata" | "strata.exe"
            ) {
                if self.engine_path.trim() != path_str {
                    self.engine_path = path_str;
                    engine_set += 1;
                }
            } else if matches!(file_name.as_str(), "launcher" | "launcher.exe") {
                if self.launcher_path.trim() != path_str {
                    self.launcher_path = path_str;
                    launcher_set += 1;
                }
            } else {
                docs_added +=
                    Self::append_paths_to_list(&mut self.docs_text, std::slice::from_ref(path));
            }
        }

        let total = docs_added + maps_added + zim_added + model_set + engine_set + launcher_set;
        if total > 0 {
            let mut parts = Vec::new();
            if docs_added > 0 {
                parts.push(format!("{docs_added} doc(s)"));
            }
            if maps_added > 0 {
                parts.push(format!(
                    "{maps_added} {}",
                    self.lang.pick("map(s)", "mapa(s)")
                ));
            }
            if zim_added > 0 {
                parts.push(format!("{zim_added} .zim"));
            }
            if model_set > 0 {
                parts.push(self.lang.pick(".gguf model", "modelo .gguf").to_string());
            }
            if engine_set > 0 {
                parts.push(self.lang.pick("local engine", "motor local").to_string());
            }
            if launcher_set > 0 {
                parts.push("launcher".to_string());
            }
            self.drop_feedback = Some(format!(
                "{}: {}.",
                self.lang
                    .pick("Added via drag and drop", "Agregado por arrastrar y soltar"),
                parts.join(", ")
            ));
            self.validation_error = None;
        }
        total
    }

    pub fn total_content_items(&self) -> usize {
        let docs = Self::parse_lines(&self.docs_text).len();
        let maps = Self::parse_lines(&self.maps_text).len();
        let zims = Self::parse_lines(&self.zim_text).len();
        let model = usize::from(!self.model_path.trim().is_empty());
        let engine = usize::from(!self.engine_path.trim().is_empty());
        docs + maps + zims + model + engine
    }

    pub fn validate_before_build(&self) -> std::result::Result<(), String> {
        let sibling = find_sibling_launcher();
        self.validate_before_build_with_fallback(sibling.as_deref())
    }

    pub fn validate_before_build_with_fallback(
        &self,
        sibling_launcher: Option<&str>,
    ) -> std::result::Result<(), String> {
        let preset_slug = self.selected_preset.trim().to_ascii_lowercase();
        if !matches!(
            preset_slug.as_str(),
            "dev" | "survival" | "medical" | "custom"
        ) {
            return Err(match self.lang {
                UiLang::En => format!(
                    "Invalid profile `{}`. Choose dev, survival, medical, or custom.",
                    self.selected_preset
                ),
                UiLang::Es => format!(
                    "Perfil inválido `{}`. Elegí dev, survival, medical o custom.",
                    self.selected_preset
                ),
            });
        }

        if self.dest_dir.trim().is_empty() {
            return Err(self
                .lang
                .pick(
                    "Select a target drive or folder in step 3 first.",
                    "Indicá primero una unidad o carpeta destino en el paso 3.",
                )
                .to_string());
        }

        let explicit_launcher = self.launcher_path.trim();
        if !explicit_launcher.is_empty() {
            if !Path::new(explicit_launcher).is_file() {
                return Err(match self.lang {
                    UiLang::En => {
                        format!("Selected `launcher` binary does not exist: `{explicit_launcher}`.")
                    }
                    UiLang::Es => {
                        format!("El binario `launcher` indicado no existe: `{explicit_launcher}`.")
                    }
                });
            }
        } else {
            let valid_sibling = sibling_launcher
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_some_and(|s| Path::new(s).is_file());
            if !valid_sibling {
                return Err(self
                    .lang
                    .pick(
                        "`launcher` was not found next to `usb-builder`. Select it in step 2 (Content).",
                        "No se encontró `launcher` junto a `usb-builder`. Seleccionalo en el paso 2 (Contenido).",
                    )
                    .to_string());
            }
        }

        let model = self.model_path.trim();
        if !model.is_empty() && !Path::new(model).is_file() {
            return Err(match self.lang {
                UiLang::En => format!("Model `.gguf` file does not exist: `{model}`."),
                UiLang::Es => format!("El modelo `.gguf` no existe: `{model}`."),
            });
        }

        let engine = self.engine_path.trim();
        if !engine.is_empty() && !Path::new(engine).is_file() {
            return Err(match self.lang {
                UiLang::En => format!("Engine binary does not exist: `{engine}`."),
                UiLang::Es => format!("El binario de motor no existe: `{engine}`."),
            });
        }

        for (label_en, label_es, text) in [
            ("documents", "documentos", &self.docs_text),
            ("maps", "mapas", &self.maps_text),
            ("ZIM encyclopedias", "enciclopedias ZIM", &self.zim_text),
        ] {
            for entry in Self::parse_lines(text) {
                if !Path::new(&entry).exists() {
                    return Err(match self.lang {
                        UiLang::En => format!("Path not found in {label_en}: `{entry}`."),
                        UiLang::Es => format!("Ruta no encontrada en {label_es}: `{entry}`."),
                    });
                }
            }
        }

        Ok(())
    }

    pub fn to_build_request(&self) -> WizardBuildRequest {
        let opt_string = |s: &str| {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        };

        WizardBuildRequest {
            preset: self.selected_preset.trim().to_ascii_lowercase(),
            dest_dir: self.dest_dir.trim().to_string(),
            launcher_path: opt_string(&self.launcher_path),
            docs_paths: Self::parse_lines(&self.docs_text),
            maps_paths: Self::parse_lines(&self.maps_text),
            zim_paths: Self::parse_lines(&self.zim_text),
            model_path: opt_string(&self.model_path),
            engine_path: opt_string(&self.engine_path),
            engine_backend: Some(self.engine_backend.clone()),
        }
    }

    pub fn job_snapshot(&self) -> WizardJobSnapshot {
        self.job
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}

impl Default for GuiAppState {
    fn default() -> Self {
        Self::new()
    }
}

/// Decodifica la entrada DIB 32-bpp sin compresión de mayor resolución dentro de un `.ico`
/// y devuelve `(rgba_top_down, width, height)`. Totalmente libre de panics y dependencias extra.
#[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
pub fn decode_ico_best_rgba(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    if bytes.len() < 6 {
        return None;
    }
    let ico_type = read_u16_le(bytes, 2)?;
    let count = usize::from(read_u16_le(bytes, 4)?);
    if ico_type != 1 || count == 0 {
        return None;
    }

    let mut best: Option<(u32, u32, usize, usize, usize, bool)> = None;
    for idx in 0..count {
        let entry_off = 6usize.checked_add(idx.checked_mul(16)?)?;
        let entry = bytes.get(entry_off..entry_off.checked_add(16)?)?;
        let img_size = read_u32_le(entry, 8)? as usize;
        let img_off = read_u32_le(entry, 12)? as usize;
        let img_end = img_off.checked_add(img_size)?;
        let img = bytes.get(img_off..img_end)?;

        // Saltar entradas embebidas en formato PNG (`89 50 4E 47`)
        if img.len() < 40 || img.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
            continue;
        }

        let header_size = read_u32_le(img, 0)? as usize;
        let width_raw = read_i32_le(img, 4)?;
        let height_raw = read_i32_le(img, 8)?;
        let planes = read_u16_le(img, 12)?;
        let bit_count = read_u16_le(img, 14)?;
        let compression = read_u32_le(img, 16)?;

        if header_size < 40 || width_raw <= 0 || height_raw == 0 || planes != 1 || bit_count != 32 {
            continue;
        }
        // Solo aceptamos BI_RGB (0) o BI_BITFIELDS (3) con 32 bpp
        if compression != 0 && compression != 3 {
            continue;
        }

        let width = width_raw as u32;
        let height = height_raw.unsigned_abs() / 2;
        if width == 0 || height == 0 {
            continue;
        }
        let pixel_bytes = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        let pixels_start = img_off.checked_add(header_size)?;
        let pixels_end = pixels_start.checked_add(pixel_bytes)?;
        if pixels_end > bytes.len() {
            continue;
        }

        let bottom_up = height_raw > 0;
        let area = width.checked_mul(height)?;
        let replace = match best {
            None => true,
            Some((bw, bh, _, _, _, _)) => area > bw.saturating_mul(bh),
        };
        if replace {
            best = Some((
                width,
                height,
                pixels_start,
                pixels_end,
                width as usize,
                bottom_up,
            ));
        }
    }

    let (width, height, pixels_start, pixels_end, row_px, bottom_up) = best?;
    let src = bytes.get(pixels_start..pixels_end)?;
    let row_bytes = row_px.checked_mul(4)?;
    let mut rgba = vec![0u8; src.len()];

    for y in 0..height as usize {
        let src_y = if bottom_up {
            height as usize - 1 - y
        } else {
            y
        };
        let src_start = src_y.checked_mul(row_bytes)?;
        let src_row = src.get(src_start..src_start.checked_add(row_bytes)?)?;
        let dst_start = y.checked_mul(row_bytes)?;
        let dst_row = rgba.get_mut(dst_start..dst_start.checked_add(row_bytes)?)?;

        for (src_px, dst_px) in src_row
            .as_chunks::<4>()
            .0
            .iter()
            .zip(dst_row.as_chunks_mut::<4>().0.iter_mut())
        {
            let [b, g, r, a] = *src_px;
            *dst_px = [r, g, b, a];
        }
    }

    Some((rgba, width, height))
}

#[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset.checked_add(2)?)?;
    let arr: [u8; 2] = slice.try_into().ok()?;
    Some(u16::from_le_bytes(arr))
}

#[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset.checked_add(4)?)?;
    let arr: [u8; 4] = slice.try_into().ok()?;
    Some(u32::from_le_bytes(arr))
}

#[cfg_attr(not(feature = "native-gui"), allow(dead_code))]
fn read_i32_le(bytes: &[u8], offset: usize) -> Option<i32> {
    let slice = bytes.get(offset..offset.checked_add(4)?)?;
    let arr: [u8; 4] = slice.try_into().ok()?;
    Some(i32::from_le_bytes(arr))
}

// ============================================================================
// Implementación nativa con `eframe` (backend `glow`) y `rfd`
// ============================================================================

#[cfg(feature = "native-gui")]
mod native {
    use std::sync::Arc;

    use anyhow::Result;
    use eframe::egui::{
        self, Align, Color32, Frame, Layout, Margin, RichText, Rounding, ScrollArea, Stroke,
        TextEdit, Vec2,
    };

    use super::{
        ARK_ICO_BYTES, ENGINE_BACKENDS, GuiAppState, UiLang, WizardStep, decode_ico_best_rgba,
    };
    use crate::wizard::{VolumeInfo, WizardJobSnapshot, start_build_job_with_notifier};

    const BG_MAIN: Color32 = Color32::from_rgb(0x0f, 0x0f, 0x10);
    const BG_CARD: Color32 = Color32::from_rgb(0x16, 0x16, 0x18);
    const BG_ELEVATED: Color32 = Color32::from_rgb(0x20, 0x20, 0x24);
    const BG_HOVER: Color32 = Color32::from_rgb(0x27, 0x27, 0x2c);
    const BORDER: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2e);
    const BORDER_STRONG: Color32 = Color32::from_rgb(0x3f, 0x3f, 0x46);
    const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xf4, 0xf4, 0xf5);
    const TEXT_MUTED: Color32 = Color32::from_rgb(0xa1, 0xa1, 0xaa);
    const TEXT_DIM: Color32 = Color32::from_rgb(0x71, 0x71, 0x7a);
    const OK_GREEN: Color32 = Color32::from_rgb(0x34, 0xd3, 0x99);
    const OK_BG: Color32 = Color32::from_rgba_premultiplied(0x0e, 0x28, 0x1f, 0xff);
    const ERR_RED: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);
    const ERR_BG: Color32 = Color32::from_rgba_premultiplied(0x33, 0x17, 0x17, 0xff);
    const CARD_ROUNDING: f32 = 8.0;

    /// Abre la ventana nativa de escritorio `Ark USB Builder` con backend OpenGL (`glow`).
    pub fn run_native_gui() -> Result<()> {
        let mut viewport = egui::ViewportBuilder::default()
            .with_title("Ark USB Builder")
            .with_inner_size([920.0, 740.0])
            .with_min_inner_size([760.0, 600.0])
            .with_drag_and_drop(true);

        if let Some((rgba, width, height)) = decode_ico_best_rgba(ARK_ICO_BYTES) {
            viewport = viewport.with_icon(Arc::new(egui::IconData {
                rgba,
                width,
                height,
            }));
        }

        let options = eframe::NativeOptions {
            renderer: eframe::Renderer::Glow,
            viewport,
            ..Default::default()
        };

        eframe::run_native(
            "Ark USB Builder",
            options,
            Box::new(|cc| Ok(Box::new(ArkBuilderApp::new(cc)))),
        )
        .map_err(|err| {
            anyhow::anyhow!("Error al iniciar la ventana nativa de Ark USB Builder: {err}")
        })
    }

    struct ArkBuilderApp {
        state: GuiAppState,
        fox_texture: Option<egui::TextureHandle>,
    }

    impl ArkBuilderApp {
        fn new(cc: &eframe::CreationContext<'_>) -> Self {
            configure_ark_style(&cc.egui_ctx);

            let fox_texture = decode_ico_best_rgba(ARK_ICO_BYTES).map(|(rgba, width, height)| {
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [width as usize, height as usize],
                    &rgba,
                );
                cc.egui_ctx
                    .load_texture("ark_fox_logo", image, egui::TextureOptions::LINEAR)
            });

            Self {
                state: GuiAppState::new(),
                fox_texture,
            }
        }

        fn handle_drag_and_drop(&mut self, ctx: &egui::Context) {
            let dropped = ctx.input(|i| i.raw.dropped_files.clone());
            if dropped.is_empty() {
                return;
            }
            let paths: Vec<std::path::PathBuf> =
                dropped.into_iter().filter_map(|f| f.path).collect();
            if !paths.is_empty() {
                self.state.add_dropped_paths(&paths);
                if self.state.step == WizardStep::Profile {
                    self.state.go_to_step(WizardStep::Content);
                }
            }
        }

        fn render_topbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let lang = self.state.lang;
            ui.horizontal(|ui| {
                if let Some(tex) = &self.fox_texture {
                    ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(30.0)));
                    ui.add_space(6.0);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new("Ark USB Builder")
                            .size(16.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.label(
                        RichText::new(lang.pick(
                            "Local wizard · 0 % external network",
                            "Asistente local · 0 % red externa",
                        ))
                        .size(11.5)
                        .color(TEXT_MUTED),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, lang.pick("Close wizard", "Cerrar asistente"), true)
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    ui.add_space(6.0);
                    Frame::none()
                        .fill(BG_CARD)
                        .stroke(Stroke::new(1.0_f32, BORDER_STRONG))
                        .rounding(Rounding::same(CARD_ROUNDING))
                        .inner_margin(Margin::symmetric(3.0, 2.0))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            ui.horizontal(|ui| {
                                if lang_toggle_button(ui, "ES", lang == UiLang::Es).clicked() {
                                    self.state.set_lang(UiLang::Es);
                                }
                                if lang_toggle_button(ui, "EN", lang == UiLang::En).clicked() {
                                    self.state.set_lang(UiLang::En);
                                }
                            });
                        });
                });
            });

            ui.add_space(12.0);
            ui.columns(4, |cols| {
                for (col, step) in cols.iter_mut().zip(WizardStep::ALL) {
                    let active = self.state.step == step;
                    let fill = if active { BG_ELEVATED } else { BG_CARD };
                    let stroke = if active {
                        Stroke::new(1.0_f32, BORDER_STRONG)
                    } else {
                        Stroke::new(1.0_f32, BORDER)
                    };
                    let badge_bg = if active { TEXT_PRIMARY } else { BG_HOVER };
                    let badge_fg = if active { BG_MAIN } else { TEXT_MUTED };
                    let text_color = if active { TEXT_PRIMARY } else { TEXT_MUTED };

                    let resp = Frame::none()
                        .fill(fill)
                        .stroke(stroke)
                        .rounding(Rounding::same(CARD_ROUNDING))
                        .inner_margin(Margin::symmetric(10.0, 9.0))
                        .show(col, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                Frame::none()
                                    .fill(badge_bg)
                                    .rounding(Rounding::same(10.0))
                                    .inner_margin(Margin::symmetric(6.0, 1.5))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(step.index().to_string())
                                                .size(11.0)
                                                .strong()
                                                .color(badge_fg),
                                        );
                                    });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(step.label_for(lang))
                                        .size(13.0)
                                        .color(text_color)
                                        .strong(),
                                );
                            });
                        })
                        .response
                        .interact(egui::Sense::click());

                    if resp.hovered() {
                        col.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        self.state.go_to_step(step);
                    }
                }
            });
        }

        fn render_footer(&mut self, ui: &mut egui::Ui) {
            let lang = self.state.lang;
            ui.horizontal(|ui| {
                let back_enabled = self.state.step != WizardStep::Profile;
                if ghost_button(ui, lang.pick("Back", "Atrás"), back_enabled).clicked() {
                    self.state.prev_step();
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.state.step != WizardStep::Build
                        && primary_button(ui, lang.pick("Next", "Siguiente"), true).clicked()
                    {
                        self.state.next_step();
                    }
                    ui.add_space(12.0);
                    let counter = match lang {
                        UiLang::En => format!("Step {} of 4", self.state.step.index()),
                        UiLang::Es => format!("Paso {} de 4", self.state.step.index()),
                    };
                    ui.label(RichText::new(counter).size(12.0).color(TEXT_DIM));
                });
            });
        }

        fn render_step_profile(&mut self, ui: &mut egui::Ui) {
            let lang = self.state.lang;
            ui.label(
                RichText::new(lang.pick(
                    "Choose your Ark USB profile",
                    "Elegí el perfil de tu unidad Ark",
                ))
                .size(21.0)
                .strong()
                .color(TEXT_PRIMARY),
            );
            ui.label(
                RichText::new(lang.pick(
                    "Each profile scaffolds a clean directory layout and suggests models, manuals, maps, and encyclopedias with zero automatic downloads.",
                    "Cada perfil prepara una estructura limpia y recomienda modelos, documentos, mapas y enciclopedias sin descargas automáticas.",
                ))
                .size(13.0)
                .color(TEXT_MUTED),
            );
            ui.add_space(14.0);

            let presets = self.state.presets.clone();
            let mut clicked_slug: Option<String> = None;

            for chunk in presets.chunks(2) {
                ui.columns(2, |cols| {
                    for (col, preset) in cols.iter_mut().zip(chunk.iter()) {
                        let selected = self.state.selected_preset == preset.slug;
                        let fill = if selected { BG_ELEVATED } else { BG_CARD };
                        let stroke = if selected {
                            Stroke::new(1.5_f32, TEXT_PRIMARY)
                        } else {
                            Stroke::new(1.0_f32, BORDER)
                        };
                        let (title, size) = localized_preset_card(&preset.slug, preset, lang);

                        let resp = Frame::none()
                            .fill(fill)
                            .stroke(stroke)
                            .rounding(Rounding::same(CARD_ROUNDING))
                            .inner_margin(Margin::same(16.0))
                            .show(col, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.set_min_height(78.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    ui.label(
                                        RichText::new(preset.slug.to_ascii_uppercase())
                                            .size(11.0)
                                            .monospace()
                                            .color(if selected {
                                                TEXT_PRIMARY
                                            } else {
                                                TEXT_MUTED
                                            }),
                                    );
                                    ui.label(
                                        RichText::new(title)
                                            .size(14.0)
                                            .strong()
                                            .color(TEXT_PRIMARY),
                                    );
                                    ui.label(RichText::new(size).size(11.5).color(TEXT_DIM));
                                });
                            })
                            .response
                            .interact(egui::Sense::click());

                        if resp.hovered() {
                            col.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked() {
                            clicked_slug = Some(preset.slug.clone());
                        }
                    }
                });
                ui.add_space(10.0);
            }

            if let Some(slug) = clicked_slug {
                self.state.select_preset(&slug);
            }

            if let Some(active) = self.state.active_preset().cloned() {
                let (persona, docs, models, maps, zims) =
                    localized_preset_details(&active.slug, &active, lang);
                ui.add_space(4.0);
                card_frame(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    detail_row(ui, lang.pick("Default persona:", "Persona base:"), &persona);
                    detail_row(ui, lang.pick("Suggested docs:", "Docs sugeridos:"), &docs);
                    detail_row(
                        ui,
                        lang.pick("Suggested GGUF models:", "Modelos GGUF sugeridos:"),
                        &models,
                    );
                    detail_row(ui, lang.pick("PMTiles maps:", "Mapas PMTiles:"), &maps);
                    detail_row(
                        ui,
                        lang.pick("ZIM encyclopedias:", "Enciclopedias ZIM:"),
                        &zims,
                    );
                });
            }
        }

        fn render_step_content(&mut self, ui: &mut egui::Ui) {
            let lang = self.state.lang;
            ui.label(
                RichText::new(lang.pick("Add your local content", "Agregá tu contenido local"))
                    .size(21.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.label(
                RichText::new(lang.pick(
                    "Use Browse buttons or drag and drop files and folders directly onto this window.",
                    "Usá los botones Examinar o arrastrá y soltá archivos y carpetas directamente sobre esta ventana.",
                ))
                .size(13.0)
                .color(TEXT_MUTED),
            );
            ui.add_space(10.0);

            if let Some(feedback) = self.state.drop_feedback.clone() {
                Frame::none()
                    .fill(OK_BG)
                    .stroke(Stroke::new(1.0_f32, OK_GREEN.linear_multiply(0.45)))
                    .rounding(Rounding::same(CARD_ROUNDING))
                    .inner_margin(Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(feedback).size(12.5).color(OK_GREEN));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .small_button(RichText::new("OK").color(OK_GREEN))
                                    .clicked()
                                {
                                    self.state.drop_feedback = None;
                                }
                            });
                        });
                    });
                ui.add_space(8.0);
            }

            // Documents (.pdf, .md, .txt)
            card_frame(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(lang.pick(
                            "Documents to index (.pdf, .md, .txt)",
                            "Documentos para indexar (.pdf, .md, .txt)",
                        ))
                        .size(13.0)
                        .color(TEXT_MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ghost_button(
                            ui,
                            lang.pick("Browse folder...", "Examinar carpeta..."),
                            true,
                        )
                        .clicked()
                            && let Some(dir) = rfd::FileDialog::new()
                                .set_title(lang.pick(
                                    "Select manuals folder",
                                    "Seleccionar carpeta de manuales",
                                ))
                                .pick_folder()
                        {
                            GuiAppState::append_paths_to_list(&mut self.state.docs_text, &[dir]);
                        }
                        if ghost_button(
                            ui,
                            lang.pick("Browse files...", "Examinar archivos..."),
                            true,
                        )
                        .clicked()
                            && let Some(files) = rfd::FileDialog::new()
                                .set_title(lang.pick("Select manuals", "Seleccionar manuales"))
                                .add_filter(lang.pick("Manuals", "Manuales"), &["pdf", "md", "txt"])
                                .pick_files()
                        {
                            GuiAppState::append_paths_to_list(&mut self.state.docs_text, &files);
                        }
                    });
                });
                ui.add_space(6.0);
                ui.add(
                    TextEdit::multiline(&mut self.state.docs_text)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace)
                        .hint_text(lang.pick(
                            "One path per line. e.g. C:\\Manuals\\Medical",
                            "Una ruta por línea. Ej.: C:\\Manuales\\Salud",
                        )),
                );
            });

            ui.add_space(10.0);
            ui.columns(2, |cols| {
                card_frame(&mut cols[0], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(lang.pick("Maps (.pmtiles)", "Mapas (.pmtiles)"))
                                .size(13.0)
                                .color(TEXT_MUTED),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ghost_button(ui, lang.pick("Browse...", "Examinar..."), true)
                                .clicked()
                                && let Some(files) =
                                    rfd::FileDialog::new()
                                        .set_title(lang.pick(
                                            "Select PMTiles maps",
                                            "Seleccionar mapas PMTiles",
                                        ))
                                        .add_filter(
                                            lang.pick("PMTiles maps", "Mapas PMTiles"),
                                            &["pmtiles"],
                                        )
                                        .pick_files()
                            {
                                GuiAppState::append_paths_to_list(
                                    &mut self.state.maps_text,
                                    &files,
                                );
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.add(
                        TextEdit::multiline(&mut self.state.maps_text)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace)
                            .hint_text(lang.pick(
                                "e.g. C:\\Maps\\region.pmtiles",
                                "Ej.: C:\\Mapas\\region.pmtiles",
                            )),
                    );
                });

                card_frame(&mut cols[1], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(
                                lang.pick("Encyclopedias (.zim)", "Enciclopedias (.zim)"),
                            )
                            .size(13.0)
                            .color(TEXT_MUTED),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ghost_button(ui, lang.pick("Browse...", "Examinar..."), true)
                                .clicked()
                                && let Some(files) =
                                    rfd::FileDialog::new()
                                        .set_title(lang.pick(
                                            "Select ZIM archives",
                                            "Seleccionar archivos ZIM",
                                        ))
                                        .add_filter(
                                            lang.pick("ZIM encyclopedias", "Enciclopedias ZIM"),
                                            &["zim"],
                                        )
                                        .pick_files()
                            {
                                GuiAppState::append_paths_to_list(&mut self.state.zim_text, &files);
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.add(
                        TextEdit::multiline(&mut self.state.zim_text)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace)
                            .hint_text(lang.pick(
                                "e.g. C:\\Zim\\wikimed_en.zim",
                                "Ej.: C:\\Zim\\wikimed_es.zim",
                            )),
                    );
                });
            });

            ui.add_space(10.0);
            ui.columns(2, |cols| {
                card_frame(&mut cols[0], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(
                                lang.pick("Quantized model (.gguf)", "Modelo cuantizado (.gguf)"),
                            )
                            .size(13.0)
                            .color(TEXT_MUTED),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ghost_button(ui, lang.pick("Browse...", "Examinar..."), true)
                                .clicked()
                                && let Some(file) = rfd::FileDialog::new()
                                    .set_title(
                                        lang.pick("Select GGUF model", "Seleccionar modelo GGUF"),
                                    )
                                    .add_filter(lang.pick("GGUF models", "Modelos GGUF"), &["gguf"])
                                    .pick_file()
                            {
                                self.state.model_path = file.to_string_lossy().to_string();
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.add(
                        TextEdit::singleline(&mut self.state.model_path)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace)
                            .hint_text(lang.pick(
                                "Optional · model-q4_k_m.gguf",
                                "Opcional · modelo-q4_k_m.gguf",
                            )),
                    );
                });

                card_frame(&mut cols[1], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(
                                lang.pick(
                                    "Local engine (llama-server)",
                                    "Motor local (llama-server)",
                                ),
                            )
                            .size(13.0)
                            .color(TEXT_MUTED),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ghost_button(ui, lang.pick("Browse...", "Examinar..."), true)
                                .clicked()
                                && let Some(file) = rfd::FileDialog::new()
                                    .set_title(lang.pick(
                                        "Select llama-server binary",
                                        "Seleccionar binario llama-server",
                                    ))
                                    .pick_file()
                            {
                                self.state.engine_path = file.to_string_lossy().to_string();
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.add(
                        TextEdit::singleline(&mut self.state.engine_path)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace)
                            .hint_text(lang.pick(
                                "Optional · llama-server.exe",
                                "Opcional · llama-server.exe",
                            )),
                    );
                });
            });

            ui.add_space(10.0);
            ui.columns(2, |cols| {
                card_frame(&mut cols[0], |ui| {
                    ui.label(
                        RichText::new(lang.pick("Engine backend", "Backend del motor"))
                            .size(13.0)
                            .color(TEXT_MUTED),
                    );
                    ui.add_space(6.0);
                    let selected_label = ENGINE_BACKENDS
                        .iter()
                        .find(|(id, _, _)| *id == self.state.engine_backend)
                        .map(|(_, en, es)| lang.pick(en, es))
                        .unwrap_or_else(|| {
                            lang.pick(
                                "CPU AVX2 (standard compatible)",
                                "CPU AVX2 (compatible estándar)",
                            )
                        });
                    egui::ComboBox::from_id_salt("engine_backend_combo")
                        .width(ui.available_width())
                        .selected_text(selected_label)
                        .show_ui(ui, |ui| {
                            for (id, en, es) in ENGINE_BACKENDS {
                                ui.selectable_value(
                                    &mut self.state.engine_backend,
                                    (*id).to_string(),
                                    lang.pick(en, es),
                                );
                            }
                        });
                });

                card_frame(&mut cols[1], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(lang.pick(
                                "launcher binary (auto-detected)",
                                "Binario launcher (autodetectado)",
                            ))
                            .size(13.0)
                            .color(TEXT_MUTED),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ghost_button(ui, lang.pick("Browse...", "Examinar..."), true)
                                .clicked()
                                && let Some(file) = rfd::FileDialog::new()
                                    .set_title(lang.pick(
                                        "Select launcher binary",
                                        "Seleccionar binario launcher",
                                    ))
                                    .pick_file()
                            {
                                self.state.launcher_path = file.to_string_lossy().to_string();
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.add(
                        TextEdit::singleline(&mut self.state.launcher_path)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace)
                            .hint_text(lang.pick(
                                "Path to launcher or launcher.exe",
                                "Ruta a launcher o launcher.exe",
                            )),
                    );
                });
            });
        }

        fn render_step_destination(&mut self, ui: &mut egui::Ui) {
            let lang = self.state.lang;
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(lang.pick(
                            "Select target USB drive",
                            "Seleccioná la unidad USB destino",
                        ))
                        .size(21.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                    );
                    ui.label(
                        RichText::new(lang.pick(
                            "Pick a mounted drive in 1 click or select a folder manually.",
                            "Elegí una unidad montada en 1 clic o seleccioná una carpeta manualmente.",
                        ))
                        .size(13.0)
                        .color(TEXT_MUTED),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, lang.pick("Rescan", "Reescanear"), true).clicked() {
                        self.state.rescan_volumes();
                    }
                });
            });
            ui.add_space(14.0);

            if self.state.volumes.is_empty() {
                card_frame(ui, |ui| {
                    ui.label(
                        RichText::new(lang.pick(
                            "No removable drives were detected automatically. Enter or browse a manual folder below.",
                            "No se detectaron unidades extraíbles automáticamente. Ingresá o elegí una carpeta manual abajo.",
                        ))
                        .size(13.0)
                        .color(TEXT_MUTED),
                    );
                });
            } else {
                let volumes = self.state.volumes.clone();
                let mut selected_vol: Option<VolumeInfo> = None;

                for chunk in volumes.chunks(2) {
                    ui.columns(2, |cols| {
                        for (col, vol) in cols.iter_mut().zip(chunk.iter()) {
                            let suggested = GuiAppState::suggested_volume_dest(vol);
                            let is_selected = self.state.dest_dir.trim() == suggested;
                            let fill = if is_selected { BG_ELEVATED } else { BG_CARD };
                            let stroke = if is_selected {
                                Stroke::new(1.5_f32, TEXT_PRIMARY)
                            } else {
                                Stroke::new(1.0_f32, BORDER)
                            };
                            let badge = if vol.is_system {
                                (lang.pick("System", "Sistema"), TEXT_DIM)
                            } else {
                                (lang.pick("Detected drive", "Unidad detectada"), OK_GREEN)
                            };

                            let resp = Frame::none()
                                .fill(fill)
                                .stroke(stroke)
                                .rounding(Rounding::same(CARD_ROUNDING))
                                .inner_margin(Margin::same(14.0))
                                .show(col, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 3.0;
                                        ui.label(
                                            RichText::new(badge.0)
                                                .size(11.0)
                                                .monospace()
                                                .color(badge.1),
                                        );
                                        ui.label(
                                            RichText::new(&vol.label)
                                                .size(14.0)
                                                .strong()
                                                .color(TEXT_PRIMARY),
                                        );
                                        ui.label(
                                            RichText::new(suggested)
                                                .size(12.0)
                                                .monospace()
                                                .color(TEXT_MUTED),
                                        );
                                    });
                                })
                                .response
                                .interact(egui::Sense::click());

                            if resp.hovered() {
                                col.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() {
                                selected_vol = Some(vol.clone());
                            }
                        }
                    });
                    ui.add_space(10.0);
                }

                if let Some(vol) = selected_vol {
                    self.state.select_volume(&vol);
                }
            }

            ui.add_space(10.0);
            card_frame(ui, |ui| {
                ui.label(
                    RichText::new(lang.pick("Exact output path", "Ruta de salida exacta"))
                        .size(13.0)
                        .color(TEXT_MUTED),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let input_width = (ui.available_width() - 170.0).max(160.0);
                    ui.add_sized(
                        [input_width, 34.0],
                        TextEdit::singleline(&mut self.state.dest_dir)
                            .font(egui::TextStyle::Monospace)
                            .hint_text(lang.pick(
                                "e.g. E:\\ark-ai  or  /media/usb/ark-ai",
                                "Ej.: E:\\ark-ai  o  /media/usb/ark-ai",
                            )),
                    );
                    if ghost_button(
                        ui,
                        lang.pick("Browse folder...", "Examinar carpeta..."),
                        true,
                    )
                    .clicked()
                        && let Some(dir) = rfd::FileDialog::new()
                            .set_title(lang.pick(
                                "Select Ark USB destination folder",
                                "Seleccionar carpeta destino del USB Ark",
                            ))
                            .pick_folder()
                    {
                        self.state.dest_dir = dir.to_string_lossy().to_string();
                        self.state.validation_error = None;
                    }
                });
            });
        }

        fn render_step_build(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            let lang = self.state.lang;
            ui.label(
                RichText::new(lang.pick("Build and verify", "Construir y verificar"))
                    .size(21.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.label(
                RichText::new(lang.pick(
                    "Runs init -> copy content -> pack -> verify in the background and generates CHECKSUMS.sha256.",
                    "Se ejecutará init -> copia de contenido -> pack -> verify en segundo plano generando CHECKSUMS.sha256.",
                ))
                .size(13.0)
                .color(TEXT_MUTED),
            );
            ui.add_space(12.0);

            let snap: WizardJobSnapshot = self.state.job_snapshot();
            let is_running = snap.state == "running";

            // Summary bar
            card_frame(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    summary_chip(
                        ui,
                        lang.pick("Profile:", "Perfil:"),
                        &self.state.selected_preset,
                    );
                    summary_chip(
                        ui,
                        lang.pick("Files:", "Archivos:"),
                        &self.state.total_content_items().to_string(),
                    );
                    let dest_display = if self.state.dest_dir.trim().is_empty() {
                        lang.pick("(unset)", "(sin definir)")
                    } else {
                        self.state.dest_dir.trim()
                    };
                    summary_chip(ui, lang.pick("Target:", "Destino:"), dest_display);
                });
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if primary_button(
                    ui,
                    lang.pick("Create Ark USB", "Crear USB Ark"),
                    !is_running,
                )
                .clicked()
                {
                    self.start_build(ctx.clone());
                }
                if is_running {
                    ui.add_space(8.0);
                    ui.spinner();
                    ui.label(
                        RichText::new(lang.pick(
                            "Building and verifying SHA-256...",
                            "Construyendo y verificando SHA-256...",
                        ))
                        .size(12.5)
                        .color(TEXT_MUTED),
                    );
                } else if snap.state == "done" {
                    ui.add_space(8.0);
                    if ghost_button(ui, lang.pick("Close wizard", "Cerrar asistente"), true)
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            });

            // Error / success banners
            if let Some(err) = self
                .state
                .validation_error
                .as_deref()
                .or(snap.error.as_deref())
            {
                ui.add_space(10.0);
                Frame::none()
                    .fill(ERR_BG)
                    .stroke(Stroke::new(1.0_f32, ERR_RED.linear_multiply(0.45)))
                    .rounding(Rounding::same(CARD_ROUNDING))
                    .inner_margin(Margin::symmetric(14.0, 10.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(RichText::new(err).size(12.5).color(ERR_RED));
                    });
            } else if snap.state == "done" {
                ui.add_space(10.0);
                let verified = snap.verified_files.unwrap_or(0);
                let checksums = snap.checksums_path.as_deref().unwrap_or("");
                let msg = match lang {
                    UiLang::En => format!(
                        "USB created and verified: {verified} file(s) intact in CHECKSUMS.sha256 ({checksums})."
                    ),
                    UiLang::Es => format!(
                        "USB creado y verificado: {verified} archivo(s) íntegros en CHECKSUMS.sha256 ({checksums})."
                    ),
                };
                Frame::none()
                    .fill(OK_BG)
                    .stroke(Stroke::new(1.0_f32, OK_GREEN.linear_multiply(0.45)))
                    .rounding(Rounding::same(CARD_ROUNDING))
                    .inner_margin(Margin::symmetric(14.0, 10.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(RichText::new(msg).size(12.5).color(OK_GREEN));
                    });
            }

            // 4 live status rows
            ui.add_space(12.0);
            for step in &snap.steps {
                let label = localized_job_step_label(&step.id, &step.label, lang);
                Frame::none()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .rounding(Rounding::same(CARD_ROUNDING))
                    .inner_margin(Margin::symmetric(14.0, 10.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).size(13.0).color(TEXT_PRIMARY));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let status_color = match step.status.as_str() {
                                    "done" => OK_GREEN,
                                    "error" => ERR_RED,
                                    "running" => TEXT_PRIMARY,
                                    _ => TEXT_DIM,
                                };
                                let detail =
                                    if step.status == "pending" && step.detail == "Pendiente" {
                                        lang.pick("Pending", "Pendiente")
                                    } else {
                                        step.detail.as_str()
                                    };
                                ui.label(
                                    RichText::new(detail)
                                        .size(12.0)
                                        .monospace()
                                        .color(status_color),
                                );
                                if step.status == "running" {
                                    ui.spinner();
                                }
                            });
                        });
                    });
                ui.add_space(6.0);
            }

            // Live log box with auto-scroll
            ui.add_space(6.0);
            card_frame(ui, |ui| {
                ui.label(
                    RichText::new(lang.pick("LIVE BUILD LOG", "REGISTRO EN TIEMPO REAL"))
                        .size(10.5)
                        .color(TEXT_DIM),
                );
                ui.add_space(6.0);
                let log_text = if snap.logs.is_empty() {
                    lang.pick("Waiting to start...", "Esperando inicio...")
                        .to_string()
                } else {
                    snap.logs.join("\n")
                };
                ScrollArea::vertical()
                    .max_height(180.0)
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            TextEdit::multiline(&mut log_text.as_str())
                                .desired_width(f32::INFINITY)
                                .frame(false)
                                .font(egui::TextStyle::Monospace)
                                .text_color(TEXT_MUTED),
                        );
                    });
            });
        }

        fn start_build(&mut self, repaint_ctx: egui::Context) {
            if let Err(msg) = self.state.validate_before_build() {
                self.state.validation_error = Some(msg);
                return;
            }
            self.state.validation_error = None;

            let req = self.state.to_build_request();
            let job_arc = Arc::clone(&self.state.job);
            if let Err((_code, msg)) = start_build_job_with_notifier(req, job_arc, move || {
                repaint_ctx.request_repaint();
            }) {
                self.state.validation_error = Some(msg);
            }
        }
    }

    impl eframe::App for ArkBuilderApp {
        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            self.handle_drag_and_drop(ctx);

            egui::TopBottomPanel::top("ark_topbar")
                .frame(
                    Frame::none()
                        .fill(BG_MAIN)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .inner_margin(Margin::symmetric(24.0, 14.0)),
                )
                .show(ctx, |ui| {
                    self.render_topbar(ui, ctx);
                });

            egui::TopBottomPanel::bottom("ark_footer")
                .frame(
                    Frame::none()
                        .fill(BG_MAIN)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .inner_margin(Margin::symmetric(24.0, 12.0)),
                )
                .show(ctx, |ui| {
                    self.render_footer(ui);
                });

            egui::CentralPanel::default()
                .frame(
                    Frame::none()
                        .fill(BG_MAIN)
                        .inner_margin(Margin::symmetric(24.0, 20.0)),
                )
                .show(ctx, |ui| {
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| match self.state.step {
                            WizardStep::Profile => self.render_step_profile(ui),
                            WizardStep::Content => self.render_step_content(ui),
                            WizardStep::Destination => self.render_step_destination(ui),
                            WizardStep::Build => self.render_step_build(ui, ctx),
                        });
                });

            // Indicador visual al arrastrar archivos sobre la ventana
            let hovering_files = ctx.input(|i| !i.raw.hovered_files.is_empty());
            if hovering_files {
                let rect = ctx.screen_rect();
                let painter = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("ark_drop_overlay"),
                ));
                painter.rect_filled(
                    rect,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(15, 15, 16, 210),
                );
                painter.rect_stroke(
                    rect.shrink(18.0),
                    Rounding::same(12.0),
                    Stroke::new(2.0_f32, TEXT_PRIMARY),
                );
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    self.state.lang.pick(
                        "Drop files or folders to add them to your Ark USB",
                        "Soltá archivos o carpetas para agregarlos a tu USB Ark",
                    ),
                    egui::FontId::proportional(18.0),
                    TEXT_PRIMARY,
                );
            }
        }
    }

    fn configure_ark_style(ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        let mut visuals = egui::Visuals::dark();
        let r = Rounding::same(CARD_ROUNDING);

        visuals.panel_fill = BG_MAIN;
        visuals.window_fill = BG_CARD;
        visuals.extreme_bg_color = BG_CARD;
        visuals.faint_bg_color = BG_ELEVATED;
        visuals.override_text_color = Some(TEXT_PRIMARY);
        visuals.window_rounding = r;
        visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.menu_rounding = r;

        visuals.widgets.noninteractive.bg_fill = BG_CARD;
        visuals.widgets.noninteractive.weak_bg_fill = BG_CARD;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.noninteractive.rounding = r;

        visuals.widgets.inactive.bg_fill = BG_CARD;
        visuals.widgets.inactive.weak_bg_fill = BG_CARD;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_STRONG);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.inactive.rounding = r;

        visuals.widgets.hovered.bg_fill = BG_HOVER;
        visuals.widgets.hovered.weak_bg_fill = BG_HOVER;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.hovered.rounding = r;

        visuals.widgets.active.bg_fill = BG_ELEVATED;
        visuals.widgets.active.weak_bg_fill = BG_ELEVATED;
        visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, TEXT_PRIMARY);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.active.rounding = r;

        visuals.widgets.open.bg_fill = BG_ELEVATED;
        visuals.widgets.open.weak_bg_fill = BG_ELEVATED;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, BORDER_STRONG);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.open.rounding = r;

        style.visuals = visuals;
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(14.0, 8.0);
        style.spacing.window_margin = Margin::same(16.0);
        ctx.set_style(style);
    }

    fn card_frame<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        Frame::none()
            .fill(BG_CARD)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .rounding(Rounding::same(CARD_ROUNDING))
            .inner_margin(Margin::same(14.0))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                add_contents(ui)
            })
            .inner
    }

    fn primary_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
        let bg = if enabled { TEXT_PRIMARY } else { BG_HOVER };
        let fg = if enabled { BG_MAIN } else { TEXT_DIM };
        ui.add_enabled(
            enabled,
            egui::Button::new(RichText::new(label).size(13.0).strong().color(fg))
                .fill(bg)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(CARD_ROUNDING))
                .min_size(Vec2::new(0.0, 34.0)),
        )
    }

    fn ghost_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
        let fg = if enabled { TEXT_PRIMARY } else { TEXT_DIM };
        ui.add_enabled(
            enabled,
            egui::Button::new(RichText::new(label).size(12.5).color(fg))
                .fill(BG_CARD)
                .stroke(Stroke::new(1.0_f32, BORDER_STRONG))
                .rounding(Rounding::same(CARD_ROUNDING))
                .min_size(Vec2::new(0.0, 32.0)),
        )
    }

    fn lang_toggle_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
        let bg = if active {
            BG_ELEVATED
        } else {
            Color32::TRANSPARENT
        };
        let fg = if active { TEXT_PRIMARY } else { TEXT_DIM };
        ui.add(
            egui::Button::new(RichText::new(label).size(11.5).strong().color(fg))
                .fill(bg)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(6.0))
                .min_size(Vec2::new(32.0, 24.0)),
        )
    }

    fn localized_preset_card<'a>(
        slug: &str,
        preset: &'a crate::wizard::WizardPresetInfo,
        lang: UiLang,
    ) -> (&'a str, &'a str) {
        if lang == UiLang::Es {
            return (&preset.title, &preset.recommended_usb_size);
        }
        match slug {
            "dev" => (
                "Air-Gapped Dev, Engineering & Systems",
                "32 GB - 64 GB (USB 3.1 / external SSD)",
            ),
            "survival" => (
                "Civil Resilience, Field & Offline Comms",
                "32 GB - 64 GB (rugged USB with optional RO switch)",
            ),
            "medical" => (
                "Triage, First Aid & Rural Medical Reference",
                "32 GB - 64 GB (USB 3.0+ verified with SHA-256)",
            ),
            "custom" => (
                "Custom Configuration",
                "Depends on selected content (16 GB - 128 GB)",
            ),
            _ => (&preset.title, &preset.recommended_usb_size),
        }
    }

    fn localized_preset_details(
        slug: &str,
        preset: &crate::wizard::WizardPresetInfo,
        lang: UiLang,
    ) -> (String, String, String, String, String) {
        if lang == UiLang::Es {
            return (
                preset.default_persona.clone(),
                preset.docs.join(" · "),
                preset.models.join(" · "),
                preset.maps.join(" · "),
                preset.zims.join(" · "),
            );
        }
        match slug {
            "dev" => (
                "code_engineer (Technical & Code) + local /v1 API for IDEs".to_string(),
                "Rust, C, Python, POSIX Shell & PowerShell refs · TCP/IP RFCs · Linux/Windows runbooks".to_string(),
                "llama-3.1-8b-instruct-abliterated-q4_k_m.gguf · glm-4.7-flash-heretic · nemotron-3.5-bolt".to_string(),
                "world-overview.pmtiles (lightweight global basemap z0-z8)".to_string(),
                "archwiki_en_all_maxi.zim · debian_en_all.zim · stackoverflow.zim".to_string(),
            ),
            "survival" => (
                "strict_rag (Documental RAG with [File.pdf - p. X] citations)".to_string(),
                "Water purification & solar disinfection · Off-grid solar 12V/24V · VHF/UHF/HF radio & UTM maps".to_string(),
                "qwen3.8-flash-next-sc117-q4_k_m.gguf (strata) · nemotron-3.5-bolt · qwen3-vl-8b + mmproj".to_string(),
                "region-topo.pmtiles (OpenStreetMap PMTiles v3 z0-z15)".to_string(),
                "wikipedia_en_all_nopic.zim · wikibooks_en_all_maxi.zim · ifixit.zim".to_string(),
            ),
            "medical" => (
                "field_medical (Clinical lookup with strict citations and diagnostic limits)".to_string(),
                "Primary care, triage & prehospital trauma PDFs · WHO essential medicines · Hygiene & sanitation".to_string(),
                "llama-3.1-8b-instruct-abliterated-q4_k_m.gguf · qwen3-vl-8b + mmproj · nemotron-3.5-bolt".to_string(),
                "regional-health.pmtiles (roads, hospitals, clinics & helipads)".to_string(),
                "wikipedia_en_medicine_maxi.zim (WikiMed)".to_string(),
            ),
            "custom" => (
                "Configurable in launcher (RAG, Code, Medical or Free)".to_string(),
                "Pick your own .pdf, .md, and .txt files or folders in the next step.".to_string(),
                "Optional: select any compatible .gguf model and llama-server binary.".to_string(),
                "Optional: include one or more regional .pmtiles v3 maps.".to_string(),
                "Optional: include .zim encyclopedias for kiwix-serve.".to_string(),
            ),
            _ => (
                preset.default_persona.clone(),
                preset.docs.join(" · "),
                preset.models.join(" · "),
                preset.maps.join(" · "),
                preset.zims.join(" · "),
            ),
        }
    }

    fn localized_job_step_label<'a>(id: &str, fallback: &'a str, lang: UiLang) -> &'a str {
        if lang == UiLang::Es {
            return fallback;
        }
        match id {
            "init" => "Prepare structure (init)",
            "content" => "Copy selected content",
            "pack" => "Package and index (pack)",
            "verify" => "Verify SHA-256 integrity (verify)",
            _ => fallback,
        }
    }

    fn detail_row(ui: &mut egui::Ui, title: &str, value: &str) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(title).size(12.5).strong().color(TEXT_PRIMARY));
            ui.label(RichText::new(value).size(12.5).color(TEXT_MUTED));
        });
    }

    fn summary_chip(ui: &mut egui::Ui, key: &str, value: &str) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.label(RichText::new(key).size(12.5).color(TEXT_MUTED));
            ui.label(
                RichText::new(value)
                    .size(12.5)
                    .monospace()
                    .color(TEXT_PRIMARY),
            );
        });
    }
}

#[cfg(feature = "native-gui")]
pub use native::run_native_gui;

// ============================================================================
// Tests unitarios headless (corren siempre sin servidor gráfico)
// ============================================================================

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::packager::{CHECKSUMS_FILENAME, run_verify};
    use crate::wizard::start_build_job_with_notifier;

    struct TempGuiDir {
        path: PathBuf,
    }

    impl TempGuiDir {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "ark_usb_gui_{label}_{}_{}",
                std::process::id(),
                nanos
            ));
            fs::create_dir_all(&path).expect("debe crear directorio temporal de prueba");
            Self { path }
        }
    }

    impl Drop for TempGuiDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn step_navigation_respects_boundaries() {
        let mut state = GuiAppState::new_with_data(list_wizard_presets(), Vec::new(), None);
        assert_eq!(state.step, WizardStep::Profile);

        state.prev_step();
        assert_eq!(state.step, WizardStep::Profile);

        state.next_step();
        assert_eq!(state.step, WizardStep::Content);
        state.next_step();
        assert_eq!(state.step, WizardStep::Destination);
        state.next_step();
        assert_eq!(state.step, WizardStep::Build);
        state.next_step();
        assert_eq!(state.step, WizardStep::Build);

        state.go_to_step(WizardStep::Content);
        assert_eq!(state.step, WizardStep::Content);
    }

    #[test]
    fn preset_selection_validates_known_slugs_and_updates_active_preset() {
        let mut state = GuiAppState::new_with_data(list_wizard_presets(), Vec::new(), None);
        assert_eq!(state.selected_preset, "survival");

        assert!(state.select_preset("DEV"));
        assert_eq!(state.selected_preset, "dev");
        assert_eq!(state.active_preset().map(|p| p.slug.as_str()), Some("dev"));

        assert!(state.select_preset("medical"));
        assert_eq!(state.selected_preset, "medical");

        assert!(state.select_preset("custom"));
        assert_eq!(state.selected_preset, "custom");

        assert!(!state.select_preset("inexistente"));
        assert_eq!(state.selected_preset, "custom");
    }

    #[test]
    fn drag_and_drop_routes_files_by_type_and_deduplicates() {
        let mut state = GuiAppState::new_with_data(list_wizard_presets(), Vec::new(), None);
        let dropped = vec![
            PathBuf::from("manual_agua.pdf"),
            PathBuf::from("notas.md"),
            PathBuf::from("manual_agua.pdf"),
            PathBuf::from("patagonia.pmtiles"),
            PathBuf::from("wikimed_es.zim"),
            PathBuf::from("llama-3.1-8b-q4_k_m.gguf"),
            PathBuf::from("llama-server.exe"),
            PathBuf::from("launcher.exe"),
        ];

        let added = state.add_dropped_paths(&dropped);
        assert_eq!(added, 7);
        assert_eq!(
            GuiAppState::parse_lines(&state.docs_text),
            vec!["manual_agua.pdf", "notas.md"]
        );
        assert_eq!(
            GuiAppState::parse_lines(&state.maps_text),
            vec!["patagonia.pmtiles"]
        );
        assert_eq!(
            GuiAppState::parse_lines(&state.zim_text),
            vec!["wikimed_es.zim"]
        );
        assert_eq!(state.model_path, "llama-3.1-8b-q4_k_m.gguf");
        assert_eq!(state.engine_path, "llama-server.exe");
        assert_eq!(state.launcher_path, "launcher.exe");
        assert_eq!(state.total_content_items(), 6);
        assert!(state.drop_feedback.is_some());

        // Volver a soltar exactamente las mismas rutas no debe duplicar ni sumar cambios
        assert_eq!(state.add_dropped_paths(&dropped), 0);
    }

    #[test]
    fn volume_selection_builds_clean_destination_paths() {
        let mut state = GuiAppState::new_with_data(list_wizard_presets(), Vec::new(), None);
        let win_vol = VolumeInfo {
            path: "E:\\".to_string(),
            label: "Unidad (E:)".to_string(),
            is_system: false,
        };
        state.select_volume(&win_vol);
        assert_eq!(state.dest_dir, "E:\\ark-ai");

        let unix_vol = VolumeInfo {
            path: "/media/usb".to_string(),
            label: "usb".to_string(),
            is_system: false,
        };
        state.select_volume(&unix_vol);
        assert_eq!(state.dest_dir, "/media/usb/ark-ai");
    }

    #[test]
    fn pre_build_validation_checks_preset_dest_launcher_and_paths() {
        let tmp = TempGuiDir::new("validate");
        let launcher = tmp.path.join("launcher.exe");
        let doc = tmp.path.join("guia.md");
        let model = tmp.path.join("modelo.gguf");
        let engine = tmp.path.join("llama-server.exe");
        fs::write(&launcher, b"LAUNCHER").unwrap();
        fs::write(&doc, b"Agua segura").unwrap();
        fs::write(&model, b"GGUF").unwrap();
        fs::write(&engine, b"ENGINE").unwrap();

        let mut state = GuiAppState::new_with_data(list_wizard_presets(), Vec::new(), None);

        // Sin destino
        assert!(state.validate_before_build_with_fallback(None).is_err());

        // Con destino pero sin launcher ni fallback
        state.dest_dir = tmp.path.join("usb_out").to_string_lossy().to_string();
        assert!(state.validate_before_build_with_fallback(None).is_err());

        // Fallback hermano válido
        assert!(
            state
                .validate_before_build_with_fallback(Some(&launcher.to_string_lossy()))
                .is_ok()
        );

        // Ruta de documento inexistente debe fallar
        state.docs_text = tmp.path.join("no_existe.pdf").to_string_lossy().to_string();
        assert!(
            state
                .validate_before_build_with_fallback(Some(&launcher.to_string_lossy()))
                .is_err()
        );

        // Todo válido
        state.docs_text = doc.to_string_lossy().to_string();
        state.model_path = model.to_string_lossy().to_string();
        state.engine_path = engine.to_string_lossy().to_string();
        state.launcher_path = launcher.to_string_lossy().to_string();
        assert!(state.validate_before_build_with_fallback(None).is_ok());

        // Preset inválido
        state.selected_preset = "bogus".to_string();
        assert!(state.validate_before_build_with_fallback(None).is_err());
    }

    #[test]
    fn embedded_ark_ico_decodes_to_64x64_rgba() {
        let (rgba, width, height) =
            decode_ico_best_rgba(ARK_ICO_BYTES).expect("ark.ico debe decodificarse sin errores");
        assert_eq!(width, 64);
        assert_eq!(height, 64);
        assert_eq!(rgba.len(), 64 * 64 * 4);
        // Al menos un píxel visible (alpha > 0)
        assert!(rgba.as_chunks::<4>().0.iter().any(|px| px[3] > 0));
    }

    #[test]
    fn build_job_with_notifier_triggers_repaint_callback_and_completes() {
        let tmp = TempGuiDir::new("notify");
        let launcher_name = if cfg!(target_os = "windows") {
            "launcher.exe"
        } else {
            "launcher"
        };
        let launcher = tmp.path.join(launcher_name);
        let doc = tmp.path.join("manual.md");
        fs::write(&launcher, b"LAUNCHER_GUI_TEST").unwrap();
        fs::write(&doc, b"Primeros auxilios basicos.").unwrap();

        let out_dir = tmp.path.join("usb_gui_out");
        let mut state = GuiAppState::new_with_data(
            list_wizard_presets(),
            Vec::new(),
            Some(launcher.to_string_lossy().to_string()),
        );
        state.docs_text = doc.to_string_lossy().to_string();
        state.dest_dir = out_dir.to_string_lossy().to_string();
        assert!(state.validate_before_build().is_ok());

        let repaints = Arc::new(AtomicUsize::new(0));
        let repaints_cb = Arc::clone(&repaints);
        let job_arc = Arc::clone(&state.job);
        start_build_job_with_notifier(state.to_build_request(), job_arc, move || {
            repaints_cb.fetch_add(1, Ordering::SeqCst);
        })
        .expect("debe iniciar el build en segundo plano");

        let mut finished = None;
        for _ in 0..1000 {
            let snap = state.job_snapshot();
            if snap.state == "done" || snap.state == "error" {
                finished = Some(snap);
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        let snap = finished.expect("el job debe terminar");
        assert_eq!(snap.state, "done", "error inesperado: {:?}", snap.error);
        assert!(repaints.load(Ordering::SeqCst) >= 4);
        assert!(out_dir.join(CHECKSUMS_FILENAME).is_file());
        assert!(run_verify(&out_dir).is_ok());
    }

    #[test]
    fn default_language_is_english_and_switches_between_en_and_es() {
        let mut state = GuiAppState::new_with_data(list_wizard_presets(), Vec::new(), None);
        assert_eq!(state.lang, UiLang::En);
        assert_eq!(
            WizardStep::ALL.map(|s| s.label_for(state.lang)),
            ["Profile", "Content", "USB Target", "Build"]
        );

        state.toggle_lang();
        assert_eq!(state.lang, UiLang::Es);
        assert_eq!(
            WizardStep::ALL.map(|s| s.label_for(state.lang)),
            ["Perfil", "Contenido", "Destino USB", "Construir"]
        );

        state.set_lang(UiLang::En);
        assert_eq!(state.lang, UiLang::En);
        assert!(
            !include_str!("gui.rs").contains('\u{2192}'),
            "gui.rs must use ASCII '->' instead of Unicode right arrow U+2192"
        );
    }
}
