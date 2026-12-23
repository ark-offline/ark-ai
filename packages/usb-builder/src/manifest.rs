//! Esquema declarativo y validación de `manifest.toml` para ensamblar distribuciones USB.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::checksum::validate_safe_rel_path;

/// Manifiesto raíz de empaquetado leído desde `manifest.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackManifest {
    pub launcher_bin: PathBuf,
    pub launcher_sha256: Option<String>,
    pub biblioteca_dir: PathBuf,
    pub catalog_path: Option<PathBuf>,
    pub kiwix_bin: Option<PathBuf>,
    pub kiwix_sha256: Option<String>,
    /// Binario opcional del motor `strata` (`engines/strata/strata[.exe]`).
    pub strata_bin: Option<PathBuf>,
    pub strata_sha256: Option<String>,
    /// Directorio opcional de Tor Portable (opt-in aislado fuera del núcleo offline -> `plugins/tor/`).
    pub tor_dir: Option<PathBuf>,
    /// Binario opcional de Tor Portable (opt-in aislado -> `plugins/tor/`).
    pub tor_bin: Option<PathBuf>,
    pub tor_sha256: Option<String>,
    /// Directorio opcional con archivos de mapas offline `.pmtiles` (`<dest_dir>/maps/`).
    pub maps_dir: Option<PathBuf>,
    /// Directorio opcional con archivos `.zim` adicionales para copiar en `<dest_dir>/biblioteca/zim/`.
    pub zim_dir: Option<PathBuf>,
    #[serde(default)]
    pub engines: Vec<EngineAsset>,
    #[serde(default)]
    pub models: Vec<ModelAsset>,
    /// Lista opcional de mapas `.pmtiles` individuales verificados por SHA-256 (`<dest_dir>/maps/`).
    #[serde(default)]
    pub maps: Vec<MapAsset>,
    /// Lista opcional de paquetes `.apk` Android offline (ej. `PrivateLM.apk` -> `apps/android/`).
    #[serde(default)]
    pub android_apks: Vec<AndroidApkAsset>,
}

/// Motor de inferencia (`llama-server` / `strata` / `bitnet`) a copiar en `<dest_dir>/engines/`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineAsset {
    pub backend: String,
    pub source: PathBuf,
    pub sha256: Option<String>,
    pub target_filename: Option<String>,
    /// Motor lógico opcional (`"llama-cpp"`, `"strata"`). Si se define, ubica el binario en
    /// `<dest_dir>/engines/<engine>/<backend>/` salvo cuando `backend == engine`.
    pub engine: Option<String>,
}

/// Modelo cuantizado `.gguf` a copiar en `<dest_dir>/models/<filename>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelAsset {
    pub filename: String,
    pub source: PathBuf,
    pub sha256: Option<String>,
}

/// Archivo de mapa offline `.pmtiles` opcional para copiar en `<dest_dir>/maps/`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapAsset {
    pub path: PathBuf,
    pub sha256: Option<String>,
    pub filename: Option<String>,
}

/// Aplicación Android `.apk` opcional para sideloading 100 % offline en `<dest_dir>/apps/android/`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidApkAsset {
    pub path: PathBuf,
    pub sha256: Option<String>,
    pub filename: Option<String>,
}

impl PackManifest {
    /// Carga `manifest.toml` desde disco, valida nombres de destino y resuelve rutas relativas
    /// respecto al directorio donde reside el propio `manifest.toml`.
    pub fn load_from_file(manifest_path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(manifest_path).with_context(|| {
            format!(
                "No se pudo leer el manifiesto `{}`",
                manifest_path.display()
            )
        })?;

        let mut parsed: Self = toml::from_str(&raw)
            .with_context(|| format!("Error de sintaxis TOML en `{}`", manifest_path.display()))?;

        let base_dir = manifest_path.parent().unwrap_or_else(|| Path::new("."));
        parsed.launcher_bin = resolve_against(base_dir, &parsed.launcher_bin);
        parsed.biblioteca_dir = resolve_against(base_dir, &parsed.biblioteca_dir);
        if let Some(ref cat) = parsed.catalog_path {
            parsed.catalog_path = Some(resolve_against(base_dir, cat));
        }
        if let Some(ref kbin) = parsed.kiwix_bin {
            parsed.kiwix_bin = Some(resolve_against(base_dir, kbin));
        }
        if let Some(ref sbin) = parsed.strata_bin {
            parsed.strata_bin = Some(resolve_against(base_dir, sbin));
        }
        if let Some(ref tdir) = parsed.tor_dir {
            parsed.tor_dir = Some(resolve_against(base_dir, tdir));
        }
        if let Some(ref tbin) = parsed.tor_bin {
            parsed.tor_bin = Some(resolve_against(base_dir, tbin));
        }
        if let Some(ref mdir) = parsed.maps_dir {
            parsed.maps_dir = Some(resolve_against(base_dir, mdir));
        }
        if let Some(ref zdir) = parsed.zim_dir {
            parsed.zim_dir = Some(resolve_against(base_dir, zdir));
        }

        for engine in &mut parsed.engines {
            validate_single_segment(&engine.backend, "engines[].backend")?;
            if let Some(ref engine_name) = engine.engine {
                validate_single_segment(engine_name, "engines[].engine")?;
            }
            if let Some(ref target_name) = engine.target_filename {
                validate_single_segment(target_name, "engines[].target_filename")?;
            }
            engine.source = resolve_against(base_dir, &engine.source);
        }

        for model in &mut parsed.models {
            validate_single_segment(&model.filename, "models[].filename")?;
            model.source = resolve_against(base_dir, &model.source);
        }

        for map_item in &mut parsed.maps {
            if let Some(ref custom_name) = map_item.filename {
                validate_single_segment(custom_name, "maps[].filename")?;
            }
            map_item.path = resolve_against(base_dir, &map_item.path);
        }

        for apk in &mut parsed.android_apks {
            if let Some(ref custom_name) = apk.filename {
                validate_single_segment(custom_name, "android_apks[].filename")?;
            }
            apk.path = resolve_against(base_dir, &apk.path);
        }

        Ok(parsed)
    }
}

fn resolve_against(base_dir: &Path, candidate: &Path) -> PathBuf {
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        base_dir.join(candidate)
    }
}

fn validate_single_segment(value: &str, field_name: &str) -> Result<()> {
    validate_safe_rel_path(value).with_context(|| format!("Valor inválido en `{field_name}`"))?;
    if value.contains('/') {
        bail!("El campo `{field_name}` (`{value}`) debe ser un nombre simple sin `/`");
    }
    Ok(())
}
