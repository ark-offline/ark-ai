//! Resolución portable de rutas relativas al ejecutable para operar desde cualquier USB/disco.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use tier_selector::{ComputeBackend, ExecutionPlan};

/// Rutas esperadas en el medio portable para inferencia local, catálogo de modelos, biblioteca RAG y Kiwix.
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

/// Resuelve la ruta al ejecutable `llama-server` correspondiente a `backend` para un SO dado.
pub fn engine_binary_for_backend_os(
    base_dir: &Path,
    backend: ComputeBackend,
    is_windows: bool,
) -> PathBuf {
    let binary_name = if is_windows {
        "llama-server.exe"
    } else {
        "llama-server"
    };

    base_dir
        .join("engines")
        .join(backend_dir_name(backend))
        .join(binary_name)
}

/// Resuelve la ruta al ejecutable `llama-server` correspondiente a `backend` en el SO anfitrión.
pub fn engine_binary_for_backend(base_dir: &Path, backend: ComputeBackend) -> PathBuf {
    engine_binary_for_backend_os(base_dir, backend, cfg!(target_os = "windows"))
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

    RuntimePaths {
        base_dir: base_dir.to_path_buf(),
        engine_binary,
        models_dir,
        model_file,
        knowledge_db_path,
        biblioteca_dir,
        kiwix_binary,
        zim_dir,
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
    }
}
