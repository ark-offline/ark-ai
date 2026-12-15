//! Catálogo multi-modelo (`catalog.toml`), autodescubrimiento `*.gguf` y evaluación por hardware.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use hw_probe::HardwareProfile;
use serde::{Deserialize, Serialize};

use crate::{ComputeBackend, ExecutionPlan, ModelTier, best_nvidia_gpu, best_vulkan_gpu};

const BYTES_PER_MB: u64 = 1024 * 1024;

/// Grado de compatibilidad estimado de un modelo `.gguf` frente al hardware anfitrión.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelCompatibility {
    Optimal,
    Partial,
    Incompatible,
}

/// Metadatos descriptivos y requisitos de recursos de un modelo local.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ModelCatalogEntry {
    pub filename: String,
    pub display_name: String,
    #[serde(default = "default_family")]
    pub family: String,
    #[serde(default)]
    pub abliterated: bool,
    #[serde(default = "default_specialty")]
    pub specialty: String,
    #[serde(default)]
    pub size_mb: u64,
    #[serde(default)]
    pub min_ram_mb: u64,
    #[serde(default)]
    pub recommended_vram_mb: u64,
    #[serde(default)]
    pub context_size: Option<u32>,
    /// Motor local que sirve este modelo (`"llama-cpp"` por defecto, `"strata"` u otro motor
    /// compatible con OpenAI ubicado en `engines/<engine>/`).
    #[serde(default)]
    pub engine: Option<String>,
    /// Nombre de archivo opcional del proyector multimodal (`mmproj`) ubicado en `/models/`.
    #[serde(default)]
    pub mmproj: Option<String>,
}

/// Motor por defecto cuando una entrada del catálogo no declara `engine`.
pub const DEFAULT_ENGINE: &str = "llama-cpp";

impl ModelCatalogEntry {
    /// Devuelve el motor efectivo de la entrada (`"llama-cpp"` si no fue declarado o está vacío).
    pub fn engine_name(&self) -> &str {
        match self.engine.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => name,
            _ => DEFAULT_ENGINE,
        }
    }
}

fn default_family() -> String {
    "GGUF".to_string()
}

fn default_specialty() -> String {
    "Propósito general offline".to_string()
}

/// Resultado de evaluar un [`ModelCatalogEntry`] contra el [`HardwareProfile`] actual.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ModelEvaluation {
    pub entry: ModelCatalogEntry,
    pub compatibility: ModelCompatibility,
    pub plan: ExecutionPlan,
    pub note: String,
}

#[derive(Deserialize, Default)]
struct CatalogFile {
    #[serde(default)]
    models: Vec<ModelCatalogEntry>,
}

/// Parsea el contenido TOML de un catálogo de modelos (`catalog.toml` o `catalog.master.toml`).
pub fn parse_catalog_toml(raw_toml: &str) -> Result<Vec<ModelCatalogEntry>, toml::de::Error> {
    let parsed: CatalogFile = toml::from_str(raw_toml)?;
    Ok(parsed.models)
}

/// Evalúa dinámicamente si un modelo puede ejecutarse de forma `Optimal`, `Partial` o `Incompatible`
/// sobre el hardware detectado, recalculando backend, capas GPU (`-ngl`), hilos (`-t`) y contexto (`-c`).
pub fn evaluate_model_for_hardware(
    hw: &HardwareProfile,
    entry: &ModelCatalogEntry,
) -> ModelEvaluation {
    let threads = hw.physical_cores.saturating_sub(1).max(1);
    let effective_size_mb = entry.size_mb.max(256);
    let effective_min_ram_mb = if entry.min_ram_mb > 0 {
        entry.min_ram_mb
    } else {
        effective_size_mb.saturating_add(1_536)
    };
    let effective_rec_vram_mb = if entry.recommended_vram_mb > 0 {
        entry.recommended_vram_mb
    } else {
        effective_size_mb.saturating_add(768)
    };

    let tier = classify_tier_by_weight(effective_size_mb);
    let default_ctx = match tier {
        ModelTier::Tier1Emergency => 2048,
        ModelTier::Tier2Standard => 4096,
        ModelTier::Tier3High => 8192,
    };

    // 1. Verificación estricta de memoria RAM mínima del host
    if effective_min_ram_mb > hw.total_ram_mb {
        let note = format!(
            "Incompatible: requiere al menos {} MB de RAM total (el host dispone de {} MB).",
            effective_min_ram_mb, hw.total_ram_mb
        );
        let fallback_backend = if hw.has_avx2 {
            ComputeBackend::CpuAvx2
        } else {
            ComputeBackend::CpuGeneric
        };
        return ModelEvaluation {
            entry: entry.clone(),
            compatibility: ModelCompatibility::Incompatible,
            plan: ExecutionPlan {
                backend: fallback_backend,
                tier,
                recommended_model: entry.filename.clone(),
                threads,
                gpu_layers: 0,
                context_size: 2048,
                reason: note.clone(),
            },
            note,
        };
    }

    let best_nvidia = best_nvidia_gpu(hw);

    // 2. Evaluación con GPU dedicada NVIDIA
    if let Some(gpu) = best_nvidia {
        if gpu.vram_mb >= effective_rec_vram_mb {
            let context_size = entry.context_size.unwrap_or(default_ctx);
            let note = format!(
                "Óptimo en CUDA ({}): {} MB VRAM cubren cómodamente los {} MB recomendados (descarga total).",
                gpu.name, gpu.vram_mb, effective_rec_vram_mb
            );
            return ModelEvaluation {
                entry: entry.clone(),
                compatibility: ModelCompatibility::Optimal,
                plan: ExecutionPlan {
                    backend: ComputeBackend::Cuda,
                    tier,
                    recommended_model: entry.filename.clone(),
                    threads,
                    gpu_layers: 99,
                    context_size,
                    reason: note.clone(),
                },
                note,
            };
        }

        if gpu.vram_mb >= 2_048 {
            let gpu_layers = estimate_partial_gpu_layers(gpu.vram_mb, effective_size_mb);
            let context_size = entry.context_size.unwrap_or(default_ctx).min(4096);
            let note = format!(
                "Parcial en CUDA ({}): {} MB VRAM para {} MB recomendados; offload híbrido de {} capas a GPU + RAM.",
                gpu.name, gpu.vram_mb, effective_rec_vram_mb, gpu_layers
            );
            return ModelEvaluation {
                entry: entry.clone(),
                compatibility: ModelCompatibility::Partial,
                plan: ExecutionPlan {
                    backend: ComputeBackend::Cuda,
                    tier,
                    recommended_model: entry.filename.clone(),
                    threads,
                    gpu_layers,
                    context_size,
                    reason: note.clone(),
                },
                note,
            };
        }
    }

    // 3. Evaluación con runtime Vulkan (GPUs dedicadas AMD / Intel Arc o integradas UMA)
    if hw.has_vulkan {
        if let Some(vgpu) = best_vulkan_gpu(hw).filter(|g| g.vram_mb >= 2_500) {
            if vgpu.vram_mb >= effective_rec_vram_mb {
                let context_size = entry.context_size.unwrap_or(default_ctx);
                let note = format!(
                    "Óptimo en Vulkan ({}): {} MB VRAM cubren cómodamente los {} MB recomendados (descarga total).",
                    vgpu.name, vgpu.vram_mb, effective_rec_vram_mb
                );
                return ModelEvaluation {
                    entry: entry.clone(),
                    compatibility: ModelCompatibility::Optimal,
                    plan: ExecutionPlan {
                        backend: ComputeBackend::Vulkan,
                        tier,
                        recommended_model: entry.filename.clone(),
                        threads,
                        gpu_layers: 99,
                        context_size,
                        reason: note.clone(),
                    },
                    note,
                };
            }

            let gpu_layers = estimate_partial_gpu_layers(vgpu.vram_mb, effective_size_mb);
            let context_size = entry.context_size.unwrap_or(default_ctx).min(4096);
            let note = format!(
                "Parcial en Vulkan ({}): {} MB VRAM para {} MB recomendados; offload híbrido de {} capas a GPU + RAM.",
                vgpu.name, vgpu.vram_mb, effective_rec_vram_mb, gpu_layers
            );
            return ModelEvaluation {
                entry: entry.clone(),
                compatibility: ModelCompatibility::Partial,
                plan: ExecutionPlan {
                    backend: ComputeBackend::Vulkan,
                    tier,
                    recommended_model: entry.filename.clone(),
                    threads,
                    gpu_layers,
                    context_size,
                    reason: note.clone(),
                },
                note,
            };
        }

        if effective_size_mb <= 2_200
            && hw.total_ram_mb >= effective_min_ram_mb.saturating_add(2_048)
        {
            let context_size = entry.context_size.unwrap_or(4096);
            let note = format!(
                "Óptimo en Vulkan: modelo liviano ({} MB) con {} MB de RAM disponible en el sistema.",
                effective_size_mb, hw.total_ram_mb
            );
            return ModelEvaluation {
                entry: entry.clone(),
                compatibility: ModelCompatibility::Optimal,
                plan: ExecutionPlan {
                    backend: ComputeBackend::Vulkan,
                    tier,
                    recommended_model: entry.filename.clone(),
                    threads,
                    gpu_layers: 35,
                    context_size,
                    reason: note.clone(),
                },
                note,
            };
        }

        let context_size = entry.context_size.unwrap_or(default_ctx).min(4096);
        let note = format!(
            "Parcial en Vulkan: aceleración compartida (20 capas) sobre {} MB RAM.",
            hw.total_ram_mb
        );
        return ModelEvaluation {
            entry: entry.clone(),
            compatibility: ModelCompatibility::Partial,
            plan: ExecutionPlan {
                backend: ComputeBackend::Vulkan,
                tier,
                recommended_model: entry.filename.clone(),
                threads,
                gpu_layers: 20,
                context_size,
                reason: note.clone(),
            },
            note,
        };
    }

    // 4. Evaluación exclusivamente en CPU
    let is_bitnet = entry.family.eq_ignore_ascii_case("bitnet")
        || entry.filename.to_ascii_lowercase().contains("bitnet");

    if hw.has_avx2
        && effective_size_mb <= 1_800
        && hw.total_ram_mb >= effective_min_ram_mb.saturating_add(1_024)
    {
        let backend = if is_bitnet {
            ComputeBackend::BitNet
        } else {
            ComputeBackend::CpuAvx2
        };
        let context_size = entry.context_size.unwrap_or(2048);
        let note = format!(
            "Óptimo en CPU ({backend:?}): modelo compacto ({} MB) acelerado con instrucciones AVX2.",
            effective_size_mb
        );
        return ModelEvaluation {
            entry: entry.clone(),
            compatibility: ModelCompatibility::Optimal,
            plan: ExecutionPlan {
                backend,
                tier,
                recommended_model: entry.filename.clone(),
                threads,
                gpu_layers: 0,
                context_size,
                reason: note.clone(),
            },
            note,
        };
    }

    let backend = if hw.has_avx2 {
        if is_bitnet {
            ComputeBackend::BitNet
        } else {
            ComputeBackend::CpuAvx2
        }
    } else {
        ComputeBackend::CpuGeneric
    };
    let context_size = entry.context_size.unwrap_or(2048).min(4096);
    let note = format!(
        "Parcial en CPU ({backend:?}): inferencia sin GPU dedicada ({} MB de peso, velocidad moderada).",
        effective_size_mb
    );

    ModelEvaluation {
        entry: entry.clone(),
        compatibility: ModelCompatibility::Partial,
        plan: ExecutionPlan {
            backend,
            tier,
            recommended_model: entry.filename.clone(),
            threads,
            gpu_layers: 0,
            context_size,
            reason: note.clone(),
        },
        note,
    }
}

/// Escanea `<models_dir>` combinando los metadatos opcionales de `<models_dir>/catalog.toml`
/// con todos los archivos `*.gguf` presentes en disco y los evalúa para `hw`.
pub fn discover_models(models_dir: &Path, hw: &HardwareProfile) -> Vec<ModelEvaluation> {
    if !models_dir.is_dir() {
        return Vec::new();
    }

    let mut catalog_map = load_catalog_map(&models_dir.join("catalog.toml"));
    let mmproj_files: HashSet<String> = catalog_map
        .values()
        .filter_map(|e| e.mmproj.as_deref())
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let Ok(read_dir) = fs::read_dir(models_dir) else {
        return Vec::new();
    };

    let mut discovered_files: Vec<(String, u64)> = Vec::new();
    for entry_res in read_dir {
        let Ok(dir_entry) = entry_res else {
            continue;
        };
        let path = dir_entry.path();
        if !path.is_file() {
            continue;
        }
        let is_gguf = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"));
        if !is_gguf {
            continue;
        }
        let Some(filename) = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_string)
        else {
            continue;
        };

        let lower_name = filename.to_ascii_lowercase();
        let is_explicit_model = catalog_map.contains_key(&filename);
        if !is_explicit_model
            && (mmproj_files.contains(&lower_name)
                || lower_name.starts_with("mmproj-")
                || lower_name.starts_with("mmproj_"))
        {
            continue;
        }

        let bytes = dir_entry.metadata().map(|m| m.len()).unwrap_or(0);
        let disk_size_mb = if bytes == 0 {
            0
        } else {
            bytes.div_ceil(BYTES_PER_MB)
        };
        discovered_files.push((filename, disk_size_mb));
    }

    discovered_files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut evaluations: Vec<ModelEvaluation> = discovered_files
        .into_iter()
        .map(|(filename, disk_size_mb)| {
            let entry = if let Some(mut cat_entry) = catalog_map.remove(&filename) {
                if cat_entry.size_mb == 0 && disk_size_mb > 0 {
                    cat_entry.size_mb = disk_size_mb;
                }
                cat_entry
            } else {
                infer_entry_from_filename(&filename, disk_size_mb)
            };
            evaluate_model_for_hardware(hw, &entry)
        })
        .collect();

    evaluations.sort_by(|a, b| {
        compatibility_rank(a.compatibility)
            .cmp(&compatibility_rank(b.compatibility))
            .then_with(|| a.entry.filename.cmp(&b.entry.filename))
    });

    evaluations
}

fn compatibility_rank(c: ModelCompatibility) -> u8 {
    match c {
        ModelCompatibility::Optimal => 0,
        ModelCompatibility::Partial => 1,
        ModelCompatibility::Incompatible => 2,
    }
}

fn load_catalog_map(catalog_path: &Path) -> BTreeMap<String, ModelCatalogEntry> {
    let mut map = BTreeMap::new();
    if !catalog_path.is_file() {
        return map;
    }
    let Ok(raw) = fs::read_to_string(catalog_path) else {
        return map;
    };
    let Ok(parsed) = toml::from_str::<CatalogFile>(&raw) else {
        return map;
    };

    for item in parsed.models {
        if !item.filename.trim().is_empty() {
            map.insert(item.filename.clone(), item);
        }
    }
    map
}

fn infer_entry_from_filename(filename: &str, disk_size_mb: u64) -> ModelCatalogEntry {
    let stem = filename
        .strip_suffix(".gguf")
        .or_else(|| filename.strip_suffix(".GGUF"))
        .unwrap_or(filename);
    let lower = stem.to_ascii_lowercase();

    let abliterated = lower.contains("abliterated") || lower.contains("uncensored");
    let family = infer_family(&lower);
    let display_name = stem.replace('_', " ");
    let specialty = if abliterated {
        "Técnico sin censura / abliterated (autodetectado)".to_string()
    } else {
        "Asistencia general offline (autodetectado)".to_string()
    };

    let effective_size = disk_size_mb.max(1);
    let min_ram_mb = effective_size.saturating_add(1_536).max(2_048);
    let recommended_vram_mb = effective_size.saturating_add(768).max(1_536);

    ModelCatalogEntry {
        filename: filename.to_string(),
        display_name,
        family,
        abliterated,
        specialty,
        size_mb: disk_size_mb,
        min_ram_mb,
        recommended_vram_mb,
        context_size: None,
        engine: None,
        mmproj: None,
    }
}

fn infer_family(lower_stem: &str) -> String {
    for (needle, label) in [
        ("qwen", "Qwen"),
        ("gemma", "Gemma"),
        ("llama", "Llama"),
        ("mistral", "Mistral"),
        ("deepseek", "DeepSeek"),
        ("phi", "Phi"),
        ("bitnet", "BitNet"),
    ] {
        if lower_stem.contains(needle) {
            return label.to_string();
        }
    }
    "GGUF Local".to_string()
}

fn classify_tier_by_weight(size_mb: u64) -> ModelTier {
    if size_mb <= 1_800 {
        ModelTier::Tier1Emergency
    } else if size_mb <= 5_500 {
        ModelTier::Tier2Standard
    } else {
        ModelTier::Tier3High
    }
}

fn estimate_partial_gpu_layers(vram_mb: u64, model_size_mb: u64) -> u32 {
    // Reservamos ~640 MB de VRAM para contexto CUDA y KV cache, y repartimos proporcionalmente ~36 capas.
    let usable_vram = vram_mb.saturating_sub(640);
    let safe_model_size = model_size_mb.max(1);
    let estimated = (usable_vram.saturating_mul(36)) / safe_model_size;
    u32::try_from(estimated.clamp(8, 32)).unwrap_or(22)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MASTER_CATALOG_TOML: &str = include_str!("../../../docs/catalog.master.toml");

    #[test]
    fn master_catalog_parses_with_multi_engine_fields_and_safe_filenames() {
        let entries = parse_catalog_toml(MASTER_CATALOG_TOML).unwrap();
        assert_eq!(entries.len(), 8);

        let expected_names = [
            "Qwen 3.8 Flash Next SC117",
            "Nemotron 3.5 Bolt",
            "Llama 3.1 8B",
            "Qwen3-VL 8B",
            "Gemma 4 12B",
            "GLM 4.7 Flash",
            "Qwen 3.8 27B",
            "Qwen 3.6 35B MoE",
        ];
        for name in expected_names {
            assert!(
                entries.iter().any(|e| e.display_name.contains(name)),
                "falta `{name}` en catalog.master.toml"
            );
        }

        let strata = entries
            .iter()
            .find(|e| e.display_name.contains("Qwen 3.8 Flash Next SC117"))
            .unwrap();
        assert_eq!(strata.engine_name(), "strata");
        assert!(strata.abliterated);

        let vl = entries
            .iter()
            .find(|e| e.display_name.contains("Qwen3-VL 8B"))
            .unwrap();
        assert!(vl.mmproj.as_deref().is_some_and(|m| m.ends_with(".gguf")));

        for entry in &entries {
            assert!(entry.filename.ends_with(".gguf"), "{}", entry.filename);
            assert!(!entry.filename.contains(['/', '\\', ':']));
            assert!(!entry.filename.contains(".."));
            assert!(matches!(entry.engine_name(), "llama-cpp" | "strata"));
            assert!(entry.size_mb > 0 && entry.min_ram_mb >= entry.size_mb);
            assert!(entry.context_size.is_some());
        }

        // Organización por tier/tamaño de USB: los requisitos de RAM nunca decrecen.
        let rams: Vec<u64> = entries.iter().map(|e| e.min_ram_mb).collect();
        assert!(rams.windows(2).all(|w| w[0] <= w[1]));
    }

    #[test]
    fn engine_name_defaults_to_llama_cpp_when_missing_or_blank() {
        let parsed = parse_catalog_toml(
            r#"
[[models]]
filename = "a.gguf"
display_name = "A"

[[models]]
filename = "b.gguf"
display_name = "B"
engine = "  "
"#,
        )
        .unwrap();
        assert!(parsed.iter().all(|e| e.engine_name() == DEFAULT_ENGINE));
        assert!(parsed.iter().all(|e| e.mmproj.is_none()));
    }
}
