//! Resolución portable de rutas relativas al ejecutable para operar desde cualquier USB/disco.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use tier_selector::{ComputeBackend, DEFAULT_ENGINE, ExecutionPlan};

/// Rutas esperadas en el medio portable para inferencia local, catálogo de modelos, biblioteca RAG, Kiwix y mapas `.pmtiles`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimePaths {
    pub base_dir: PathBuf,
    pub engine_binary: PathBuf,
    pub models_dir: PathBuf,
    pub model_file: PathBuf,
    pub knowledge_db_path: PathBuf,
    pub biblioteca_dir: PathBuf,
    pub kiwix_binary: PathBuf,
    pub zim_dir: PathBuf,
    pub maps_dir: PathBuf,
}

/// Nombre canónico del subdirectorio de motor dentro de `<base_dir>/engines/`.
pub fn backend_dir_name(backend: ComputeBackend) -> &'static str {
    match backend {
        ComputeBackend::Cuda => "cuda",
        ComputeBackend::Vulkan => "vulkan",
        ComputeBackend::CpuAvx2 => "cpu-avx2",
        ComputeBackend::CpuGeneric => "cpu-generic",
        ComputeBackend::BitNet => "bitnet",
    }
}

/// Normaliza el identificador del motor declarado en `catalog.toml` (`"llama-cpp"` por defecto).
pub fn normalize_engine_name(raw_engine: Option<&str>) -> String {
    match raw_engine.map(str::trim) {
        None | Some("") => DEFAULT_ENGINE.to_string(),
        Some(name) => {
            let lower = name.to_ascii_lowercase();
            if lower == "llama.cpp" || lower == "llama_cpp" || lower == "llama-server" {
                DEFAULT_ENGINE.to_string()
            } else {
                lower
            }
        }
    }
}

/// Verifica que un identificador de motor sea un segmento simple libre de *path traversal*.
pub fn is_safe_engine_identifier(engine: &str) -> bool {
    !engine.is_empty()
        && engine != "."
        && engine != ".."
        && !engine.contains("..")
        && !engine.contains('/')
        && !engine.contains('\\')
        && !engine.contains(':')
        && !engine.contains('\0')
}

/// Devuelve la lista priorizada de rutas candidatas para un motor (`"llama-cpp"`, `"strata"`, etc.),
/// preservando 100 % de retrocompatibilidad con `engines/<backend>/llama-server[.exe]` y `engines/llama-server[.exe]`.
pub fn candidate_engine_binaries_for_os(
    base_dir: &Path,
    engine_name: &str,
    backend: ComputeBackend,
    is_windows: bool,
) -> Vec<PathBuf> {
    let normalized = normalize_engine_name(Some(engine_name));
    let engines_root = base_dir.join("engines");
    let backend_sub = backend_dir_name(backend);

    if !is_safe_engine_identifier(&normalized) {
        return vec![engines_root.join("__invalid_engine__")];
    }

    if normalized == DEFAULT_ENGINE {
        let bin = if is_windows {
            "llama-server.exe"
        } else {
            "llama-server"
        };
        let mut candidates = vec![
            engines_root.join(backend_sub).join(bin),
            engines_root.join("llama-cpp").join(backend_sub).join(bin),
            engines_root.join("llama-cpp").join(bin),
        ];
        if !is_windows {
            candidates.push(engines_root.join("metal").join(bin));
        }
        candidates.push(engines_root.join(bin));
        candidates
    } else {
        let bin = if is_windows {
            format!("{normalized}.exe")
        } else {
            normalized.clone()
        };
        vec![
            engines_root.join(&normalized).join(&bin),
            engines_root.join(&normalized).join(backend_sub).join(&bin),
            engines_root.join(&bin),
        ]
    }
}

/// Resuelve la ruta al binario del motor solicitado (`"llama-cpp"`, `"strata"`, etc.) para un SO dado.
/// Si alguno de los candidatos portables existe en disco lo devuelve; de lo contrario retorna la ruta
/// canónica primaria esperada para informar diagnósticos precisos sin fallar.
pub fn resolve_engine_binary_for_os(
    base_dir: &Path,
    engine_name: &str,
    backend: ComputeBackend,
    is_windows: bool,
) -> PathBuf {
    let candidates = candidate_engine_binaries_for_os(base_dir, engine_name, backend, is_windows);
    for candidate in &candidates {
        if candidate.is_file() {
            return candidate.clone();
        }
    }
    candidates
        .into_iter()
        .next()
        .unwrap_or_else(|| base_dir.join("engines").join("llama-server"))
}

/// Resuelve la ruta al binario del motor solicitado en el SO anfitrión.
pub fn resolve_engine_binary(
    base_dir: &Path,
    engine_name: &str,
    backend: ComputeBackend,
) -> PathBuf {
    resolve_engine_binary_for_os(base_dir, engine_name, backend, cfg!(target_os = "windows"))
}

/// Resuelve la ruta al ejecutable `llama-server` correspondiente a `backend` para un SO dado.
pub fn engine_binary_for_backend_os(
    base_dir: &Path,
    backend: ComputeBackend,
    is_windows: bool,
) -> PathBuf {
    resolve_engine_binary_for_os(base_dir, DEFAULT_ENGINE, backend, is_windows)
}

/// Resuelve la ruta portable esperada para el binario opcional `kiwix-serve` según el SO.
pub fn kiwix_binary_for_os(base_dir: &Path, is_windows: bool) -> PathBuf {
    let bin_name = if is_windows {
        "kiwix-serve.exe"
    } else {
        "kiwix-serve"
    };
    base_dir.join("plugins").join("kiwix").join(bin_name)
}

/// Escanea `<base_dir>/biblioteca/zim` y devuelve los archivos `*.zim` ordenados por nombre.
pub fn discover_zim_files(zim_dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(zim_dir) else {
        return Vec::new();
    };

    let mut zims: Vec<PathBuf> = entries
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("zim"))
        })
        .collect();

    zims.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    zims
}

/// Obtiene el directorio base a partir de la ruta del ejecutable actual.
pub fn resolve_base_dir_from_exe(exe_path: &Path) -> Result<PathBuf> {
    exe_path.parent().map(Path::to_path_buf).with_context(|| {
        format!(
            "No se pudo determinar el directorio padre del ejecutable `{}`",
            exe_path.display()
        )
    })
}

/// Construye las rutas portables del binario `llama-server`, el directorio `models/`,
/// el archivo `.gguf` inicial, `rag/knowledge.sqlite` y `biblioteca/` para un SO dado.
pub fn resolve_runtime_paths_for_os(
    base_dir: &Path,
    plan: &ExecutionPlan,
    is_windows: bool,
) -> RuntimePaths {
    let engine_binary = engine_binary_for_backend_os(base_dir, plan.backend, is_windows);
    let models_dir = base_dir.join("models");
    let model_file = models_dir.join(&plan.recommended_model);
    let knowledge_db_path = base_dir.join("rag").join("knowledge.sqlite");
    let biblioteca_dir = base_dir.join("biblioteca");
    let kiwix_binary = kiwix_binary_for_os(base_dir, is_windows);
    let zim_dir = biblioteca_dir.join("zim");
    let maps_dir = base_dir.join("maps");

    RuntimePaths {
        base_dir: base_dir.to_path_buf(),
        engine_binary,
        models_dir,
        model_file,
        knowledge_db_path,
        biblioteca_dir,
        kiwix_binary,
        zim_dir,
        maps_dir,
    }
}

/// Resuelve las rutas portables en tiempo de ejecución a partir de `std::env::current_exe()`.
pub fn resolve_runtime_paths(plan: &ExecutionPlan) -> Result<RuntimePaths> {
    let exe = std::env::current_exe()
        .context("No se pudo obtener la ruta del ejecutable actual (`current_exe`)")?;
    let base_dir = resolve_base_dir_from_exe(&exe)?;
    Ok(resolve_runtime_paths_for_os(
        &base_dir,
        plan,
        cfg!(target_os = "windows"),
    ))
}

#[cfg(test)]
mod tests {
    use tier_selector::ModelTier;

    use super::*;

    fn sample_plan(backend: ComputeBackend, model: &str) -> ExecutionPlan {
        ExecutionPlan {
            backend,
            tier: ModelTier::Tier2Standard,
            recommended_model: model.to_string(),
            threads: 4,
            gpu_layers: 22,
            context_size: 4096,
            reason: "Test portable paths".to_string(),
        }
    }

    #[test]
    #[cfg(windows)]
    fn resolves_windows_usb_portable_paths_correctly() {
        let exe = Path::new(r"E:\ark-ai\launcher.exe");
        let base_dir = resolve_base_dir_from_exe(exe).unwrap();
        let plan = sample_plan(ComputeBackend::Cuda, "tier2-standard.gguf");

        let paths = resolve_runtime_paths_for_os(&base_dir, &plan, true);

        let expected_base = PathBuf::from(r"E:\ark-ai");
        assert_eq!(paths.base_dir, expected_base);
        assert_eq!(paths.models_dir, expected_base.join("models"));
        assert_eq!(
            paths.engine_binary,
            expected_base
                .join("engines")
                .join("cuda")
                .join("llama-server.exe")
        );
        assert_eq!(
            paths.model_file,
            expected_base.join("models").join("tier2-standard.gguf")
        );
        assert_eq!(
            paths.knowledge_db_path,
            expected_base.join("rag").join("knowledge.sqlite")
        );
        assert_eq!(paths.biblioteca_dir, expected_base.join("biblioteca"));
        assert_eq!(
            paths.kiwix_binary,
            expected_base
                .join("plugins")
                .join("kiwix")
                .join("kiwix-serve.exe")
        );
        assert_eq!(paths.zim_dir, expected_base.join("biblioteca").join("zim"));
        assert_eq!(paths.maps_dir, expected_base.join("maps"));
    }

    #[test]
    fn resolves_linux_mount_portable_paths_correctly() {
        let mount_root = PathBuf::from("/mnt/usb_survival/ark-ai");
        let exe = mount_root.join("launcher");
        let base_dir = resolve_base_dir_from_exe(&exe).unwrap();
        let plan = sample_plan(ComputeBackend::BitNet, "tier1-emergency.gguf");

        let paths = resolve_runtime_paths_for_os(&base_dir, &plan, false);

        assert_eq!(paths.base_dir, mount_root);
        assert_eq!(paths.models_dir, mount_root.join("models"));
        assert_eq!(
            paths.engine_binary,
            mount_root
                .join("engines")
                .join("bitnet")
                .join("llama-server")
        );
        assert_eq!(
            paths.model_file,
            mount_root.join("models").join("tier1-emergency.gguf")
        );
        assert_eq!(
            paths.knowledge_db_path,
            mount_root.join("rag").join("knowledge.sqlite")
        );
        assert_eq!(paths.biblioteca_dir, mount_root.join("biblioteca"));
        assert_eq!(
            paths.kiwix_binary,
            mount_root.join("plugins").join("kiwix").join("kiwix-serve")
        );
        assert_eq!(paths.zim_dir, mount_root.join("biblioteca").join("zim"));
        assert_eq!(paths.maps_dir, mount_root.join("maps"));
    }

    #[test]
    fn selects_exe_suffix_when_targeting_windows_cross_platform() {
        let base_dir = PathBuf::from("portable_kit");
        let plan = sample_plan(ComputeBackend::Vulkan, "tier2-standard.gguf");

        let win_paths = resolve_runtime_paths_for_os(&base_dir, &plan, true);
        let unix_paths = resolve_runtime_paths_for_os(&base_dir, &plan, false);

        assert_eq!(
            win_paths.engine_binary,
            base_dir
                .join("engines")
                .join("vulkan")
                .join("llama-server.exe")
        );
        assert_eq!(
            unix_paths.engine_binary,
            base_dir.join("engines").join("vulkan").join("llama-server")
        );
        assert_eq!(unix_paths.models_dir, base_dir.join("models"));
        assert_eq!(
            unix_paths.knowledge_db_path,
            base_dir.join("rag").join("knowledge.sqlite")
        );
        assert_eq!(unix_paths.biblioteca_dir, base_dir.join("biblioteca"));
        assert_eq!(
            win_paths.kiwix_binary,
            base_dir
                .join("plugins")
                .join("kiwix")
                .join("kiwix-serve.exe")
        );
        assert_eq!(
            unix_paths.kiwix_binary,
            base_dir.join("plugins").join("kiwix").join("kiwix-serve")
        );
        assert_eq!(unix_paths.zim_dir, base_dir.join("biblioteca").join("zim"));
        assert_eq!(unix_paths.maps_dir, base_dir.join("maps"));
    }

    #[test]
    fn resolves_multi_engine_strata_and_llama_cpp_with_backward_compatibility() {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let tmp_root = std::env::temp_dir().join(format!(
            "ark_multi_engine_paths_{}_{}",
            std::process::id(),
            nanos
        ));

        // 1) Sin archivos en disco: devuelve rutas primarias esperadas para llama-cpp y strata
        assert_eq!(
            resolve_engine_binary_for_os(&tmp_root, "strata", ComputeBackend::Cuda, true),
            tmp_root.join("engines").join("strata").join("strata.exe")
        );
        assert_eq!(
            resolve_engine_binary_for_os(&tmp_root, "strata", ComputeBackend::Vulkan, false),
            tmp_root.join("engines").join("strata").join("strata")
        );
        assert_eq!(
            resolve_engine_binary_for_os(&tmp_root, "llama-cpp", ComputeBackend::Cuda, true),
            tmp_root
                .join("engines")
                .join("cuda")
                .join("llama-server.exe")
        );

        // 2) Layout nuevo `engines/llama-cpp/llama-server.exe` se autodescubre si no existe `engines/cuda/`
        let llama_sub = tmp_root.join("engines").join("llama-cpp");
        fs::create_dir_all(&llama_sub).unwrap();
        let llama_bin = llama_sub.join("llama-server.exe");
        fs::write(&llama_bin, b"DUMMY_LLAMA_CPP").unwrap();
        assert_eq!(
            resolve_engine_binary_for_os(&tmp_root, "llama-cpp", ComputeBackend::Cuda, true),
            llama_bin
        );

        // 3) Layout legacy `engines/llama-server` en raíz de engines/ también mantiene retrocompatibilidad
        let _ = fs::remove_file(&llama_bin);
        let legacy_flat = tmp_root.join("engines").join("llama-server");
        fs::write(&legacy_flat, b"DUMMY_LEGACY").unwrap();
        assert_eq!(
            resolve_engine_binary_for_os(&tmp_root, "llama-cpp", ComputeBackend::CpuAvx2, false),
            legacy_flat
        );

        // 4) Layout `engines/metal/llama-server` en Unix/macOS se autodescubre antes del fallback plano
        let metal_dir = tmp_root.join("engines").join("metal");
        fs::create_dir_all(&metal_dir).unwrap();
        let metal_bin = metal_dir.join("llama-server");
        fs::write(&metal_bin, b"DUMMY_METAL").unwrap();
        assert_eq!(
            resolve_engine_binary_for_os(&tmp_root, "llama-cpp", ComputeBackend::CpuGeneric, false),
            metal_bin
        );

        // 5) Layout `engines/strata/strata` se resuelve limpiamente
        let strata_dir = tmp_root.join("engines").join("strata");
        fs::create_dir_all(&strata_dir).unwrap();
        let strata_bin = strata_dir.join("strata");
        fs::write(&strata_bin, b"DUMMY_STRATA").unwrap();
        assert_eq!(
            resolve_engine_binary_for_os(&tmp_root, "strata", ComputeBackend::Vulkan, false),
            strata_bin
        );

        let _ = fs::remove_dir_all(&tmp_root);
    }

    #[test]
    fn strata_engine_identifiers_are_normalized_and_traversal_is_rejected() {
        assert_eq!(normalize_engine_name(None), "llama-cpp");
        assert_eq!(normalize_engine_name(Some("  ")), "llama-cpp");
        assert_eq!(normalize_engine_name(Some("llama.cpp")), "llama-cpp");
        assert_eq!(normalize_engine_name(Some("Strata")), "strata");

        assert!(is_safe_engine_identifier("strata"));
        for bad in [
            "",
            ".",
            "..",
            "../strata",
            "engines/strata",
            "a\\b",
            "C:strata",
        ] {
            assert!(!is_safe_engine_identifier(bad), "{bad}");
        }

        let base = Path::new("usb_root");
        let candidates =
            candidate_engine_binaries_for_os(base, "Strata", ComputeBackend::Cuda, true);
        assert_eq!(
            candidates.first(),
            Some(&base.join("engines").join("strata").join("strata.exe"))
        );
        assert!(
            candidates
                .iter()
                .all(|c| c.starts_with(base.join("engines")))
        );

        let rejected =
            resolve_engine_binary_for_os(base, "../../evil", ComputeBackend::CpuAvx2, false);
        assert_eq!(rejected, base.join("engines").join("__invalid_engine__"));
    }
}
