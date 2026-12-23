//! Gestión del ciclo de vida y hot-swap multi-motor (`llama-cpp`, `strata`, etc.) en loopback.

use std::path::Path;
use std::process::Stdio;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use tier_selector::{DEFAULT_ENGINE, ExecutionPlan, ModelEvaluation};
use tokio::process::{Child, Command};

use crate::paths::{
    RuntimePaths, is_safe_engine_identifier, normalize_engine_name, resolve_engine_binary,
};

/// Puerto local fijo en loopback para el motor de inferencia activo (`127.0.0.1:8081`).
pub const LLAMA_SERVER_PORT: u16 = 8081;

/// Estado observable del motor de inferencia local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineStatus {
    Running,
    MissingAssets {
        expected_engine: String,
        expected_model: String,
    },
    Error(String),
}

/// Construye los argumentos CLI para el motor seleccionado forzando siempre escucha exclusiva
/// en `127.0.0.1:<port>` (política `00-offline-strict`).
pub fn build_engine_args(
    engine_name: &str,
    plan: &ExecutionPlan,
    model_path: &str,
    mmproj_path: Option<&str>,
    port: u16,
) -> Vec<String> {
    let normalized = normalize_engine_name(Some(engine_name));
    let mut args = if normalized == DEFAULT_ENGINE {
        plan.to_llama_server_args(model_path, port)
    } else {
        // Argumentos estándar para `strata` y motores locales compatibles con OpenAI en loopback
        vec![
            "--model".to_string(),
            model_path.to_string(),
            "--host".to_string(),
            "127.0.0.1".to_string(),
            "--port".to_string(),
            port.to_string(),
            "--threads".to_string(),
            plan.threads.to_string(),
            "--ctx-size".to_string(),
            plan.context_size.to_string(),
            "--gpu-layers".to_string(),
            plan.gpu_layers.to_string(),
        ]
    };

    if let Some(mmproj) = mmproj_path {
        args.push("--mmproj".to_string());
        args.push(mmproj.to_string());
    }

    args
}

/// Supervisor multi-motor (`llama-server`, `strata`, etc.), protegido por `Arc<tokio::sync::Mutex<Self>>`.
pub struct EngineSupervisor {
    status: EngineStatus,
    child: Option<Child>,
    active_model: Option<String>,
    active_engine: String,
    active_plan: ExecutionPlan,
}

impl EngineSupervisor {
    /// Intenta iniciar el motor por defecto (`llama-cpp`) con los artefactos iniciales; si faltan, degrada a `MissingAssets`.
    #[cfg(test)]
    pub fn spawn_or_degrade(paths: &RuntimePaths, plan: &ExecutionPlan) -> Self {
        Self::start(paths, plan, DEFAULT_ENGINE, None)
    }

    /// Inicia el supervisor especificando explícitamente el motor (`"llama-cpp"`, `"strata"`, etc.)
    /// y un proyector multimodal opcional (`mmproj`).
    pub fn start(
        paths: &RuntimePaths,
        plan: &ExecutionPlan,
        engine_raw: &str,
        mmproj_filename: Option<&str>,
    ) -> Self {
        let engine_name = normalize_engine_name(Some(engine_raw));
        let engine_bin = if engine_name == DEFAULT_ENGINE {
            if paths.engine_binary.is_file() {
                paths.engine_binary.clone()
            } else {
                resolve_engine_binary(&paths.base_dir, &engine_name, plan.backend)
            }
        } else {
            resolve_engine_binary(&paths.base_dir, &engine_name, plan.backend)
        };

        let resolved_mmproj = resolve_optional_mmproj(&paths.models_dir, mmproj_filename);

        let (status, child, active_model) = Self::spawn_process(
            &paths.base_dir,
            &engine_name,
            &engine_bin,
            &paths.model_file,
            &plan.recommended_model,
            resolved_mmproj.as_deref(),
            plan,
        );

        Self {
            status,
            child,
            active_model,
            active_engine: engine_name,
            active_plan: plan.clone(),
        }
    }

    /// Devuelve el nombre de archivo del modelo actualmente en ejecución (`Some`), o `None` si no corre.
    pub fn active_model(&mut self) -> Option<String> {
        let _ = self.status();
        self.active_model.clone()
    }

    /// Devuelve el identificador normalizado del motor actualmente configurado (`"llama-cpp"`, `"strata"`, etc.).
    pub fn active_engine(&self) -> &str {
        &self.active_engine
    }

    /// Devuelve el plan de ejecución actualmente configurado (inicial o tras hot-swap).
    pub fn active_plan(&self) -> &ExecutionPlan {
        &self.active_plan
    }

    #[cfg(test)]
    pub fn new_running_for_test(plan: ExecutionPlan) -> Self {
        Self {
            status: EngineStatus::Running,
            child: None,
            active_model: Some(plan.recommended_model.clone()),
            active_engine: DEFAULT_ENGINE.to_string(),
            active_plan: plan,
        }
    }

    /// Devuelve el estado actualizado del motor, detectando si el subproceso terminó inesperadamente.
    pub fn status(&mut self) -> EngineStatus {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(Some(exit_status)) => {
                    self.status = EngineStatus::Error(format!(
                        "El motor `{}` finalizó inesperadamente ({exit_status})",
                        self.active_engine
                    ));
                    self.child = None;
                    self.active_model = None;
                }
                Ok(None) => {}
                Err(err) => {
                    self.status = EngineStatus::Error(format!(
                        "Error al inspeccionar el proceso `{}`: {err}",
                        self.active_engine
                    ));
                    self.child = None;
                    self.active_model = None;
                }
            }
        }
        self.status.clone()
    }

    /// Realiza hot-swap en caliente: detiene limpiamente el motor activo (si existe)
    /// e inicia el motor requerido por `eval.entry.engine` (`"llama-cpp"` por defecto o `"strata"`).
    pub async fn switch_model(
        &mut self,
        runtime_paths: &RuntimePaths,
        eval: &ModelEvaluation,
    ) -> Result<EngineStatus> {
        self.shutdown().await;

        let requested_engine = normalize_engine_name(eval.entry.engine.as_deref());
        if !is_safe_engine_identifier(&requested_engine) {
            let status = EngineStatus::Error(format!(
                "Identificador de motor inválido o inseguro en catálogo: `{requested_engine}`"
            ));
            self.status = status.clone();
            return Ok(status);
        }

        let target_engine_bin = resolve_engine_binary(
            &runtime_paths.base_dir,
            &requested_engine,
            eval.plan.backend,
        );
        let target_model = runtime_paths.models_dir.join(&eval.entry.filename);
        let resolved_mmproj =
            resolve_optional_mmproj(&runtime_paths.models_dir, eval.entry.mmproj.as_deref());

        tracing::info!(
            model = %eval.entry.filename,
            engine = %requested_engine,
            backend = ?eval.plan.backend,
            gpu_layers = eval.plan.gpu_layers,
            context_size = eval.plan.context_size,
            "Ejecutando hot-swap multi-motor local"
        );

        let (status, child, active_model) = Self::spawn_process(
            &runtime_paths.base_dir,
            &requested_engine,
            &target_engine_bin,
            &target_model,
            &eval.entry.filename,
            resolved_mmproj.as_deref(),
            &eval.plan,
        );

        self.status = status.clone();
        self.child = child;
        self.active_model = active_model;
        self.active_engine = requested_engine;
        self.active_plan = eval.plan.clone();

        Ok(status)
    }

    /// Detiene limpiamente el subproceso del motor activo.
    pub async fn shutdown(&mut self) {
        self.active_model = None;
        if let Some(mut child) = self.child.take() {
            tracing::info!(engine = %self.active_engine, "Deteniendo subproceso de motor local...");
            if let Err(err) = child.kill().await {
                tracing::debug!(error = %err, "Aviso al enviar señal de cierre al motor local");
            }
            let _ = child.wait().await;
            tracing::info!(engine = %self.active_engine, "Subproceso de motor finalizado limpiamente.");
        }
    }

    fn spawn_process(
        base_dir: &Path,
        engine_name: &str,
        engine_binary: &Path,
        model_file: &Path,
        model_filename: &str,
        mmproj_file: Option<&Path>,
        plan: &ExecutionPlan,
    ) -> (EngineStatus, Option<Child>, Option<String>) {
        let engine_exists = engine_binary.is_file();
        let model_exists = model_file.is_file();

        if !engine_exists || !model_exists {
            tracing::warn!(
                engine_name = %engine_name,
                engine = %engine_binary.display(),
                engine_exists,
                model = %model_file.display(),
                model_exists,
                "Activos de inferencia ausentes; degradando limpiamente sin pánico"
            );

            // Para motores alternativos solicitados explícitamente (ej. `strata`) cuyo binario falta,
            // si el modelo `.gguf` sí existe pero falta el motor en `engines/<engine>/`, exponemos
            // `MissingAssets` con la ruta exacta esperada para diagnóstico uniforme y sin crash.
            return (
                EngineStatus::MissingAssets {
                    expected_engine: engine_binary.display().to_string(),
                    expected_model: model_file.display().to_string(),
                },
                None,
                None,
            );
        }

        let model_arg = model_file.to_string_lossy().into_owned();
        let mmproj_arg = mmproj_file.map(|p| p.to_string_lossy().into_owned());
        let args = build_engine_args(
            engine_name,
            plan,
            &model_arg,
            mmproj_arg.as_deref(),
            LLAMA_SERVER_PORT,
        );

        let spawn_result = Command::new(engine_binary)
            .args(&args)
            .current_dir(base_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn();

        match spawn_result {
            Ok(child) => {
                tracing::info!(
                    engine_name = %engine_name,
                    binary = %engine_binary.display(),
                    model = %model_filename,
                    port = LLAMA_SERVER_PORT,
                    "Motor de inferencia local iniciado en 127.0.0.1"
                );
                (
                    EngineStatus::Running,
                    Some(child),
                    Some(model_filename.to_string()),
                )
            }
            Err(err) => {
                tracing::error!(
                    engine_name = %engine_name,
                    error = %err,
                    "Error al iniciar el motor local; degradando a modo diagnóstico"
                );
                (
                    EngineStatus::Error(format!(
                        "Fallo al ejecutar motor `{engine_name}` en `{}`: {err}",
                        engine_binary.display()
                    )),
                    None,
                    None,
                )
            }
        }
    }
}

/// Resuelve y valida de forma segura un proyector multimodal (`mmproj`) opcional dentro de `models_dir`.
/// Rechaza cualquier intento de *path traversal* y, si el archivo falta en disco, registra una
/// advertencia clara para degradar a modo solo texto sin interrumpir el arranque del motor.
pub fn resolve_optional_mmproj(
    models_dir: &Path,
    mmproj_filename: Option<&str>,
) -> Option<std::path::PathBuf> {
    let raw = mmproj_filename?.trim();
    if raw.is_empty() {
        return None;
    }

    if raw == "."
        || raw == ".."
        || raw.contains("..")
        || raw.contains('/')
        || raw.contains('\\')
        || raw.contains(':')
        || raw.contains('\0')
    {
        tracing::warn!(
            mmproj = %raw,
            "Proyector mmproj rechazado por seguridad (path traversal no permitido); iniciando en modo solo texto"
        );
        return None;
    }

    let candidate = models_dir.join(raw);
    if !candidate.is_file() {
        tracing::warn!(
            mmproj = %raw,
            expected_path = %candidate.display(),
            "Proyector mmproj ausente en models/; iniciando motor en modo solo texto"
        );
        return None;
    }

    // Validación adicional de contención canónica para bloquear enlaces simbólicos fuera de models/
    if let (Ok(dir_canon), Ok(cand_canon)) = (models_dir.canonicalize(), candidate.canonicalize())
        && !cand_canon.starts_with(&dir_canon)
    {
        tracing::warn!(
            mmproj = %raw,
            resolved_path = %cand_canon.display(),
            "Proyector mmproj fuera del directorio models/; iniciando en modo solo texto"
        );
        return None;
    }

    tracing::info!(
        mmproj = %raw,
        path = %candidate.display(),
        "Proyector multimodal mmproj validado y habilitado"
    );
    Some(candidate)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use tier_selector::{ComputeBackend, ModelTier};

    use super::*;

    #[tokio::test]
    async fn degrades_gracefully_when_engine_or_model_is_missing() {
        let fake_base = PathBuf::from("__non_existent_usb_root_ark_ai_test__");
        #[cfg(target_os = "windows")]
        let expected_llama_bin = "llama-server.exe";
        #[cfg(not(target_os = "windows"))]
        let expected_llama_bin = "llama-server";

        #[cfg(target_os = "windows")]
        let expected_kiwix_bin = "kiwix-serve.exe";
        #[cfg(not(target_os = "windows"))]
        let expected_kiwix_bin = "kiwix-serve";

        let paths = RuntimePaths {
            base_dir: fake_base.clone(),
            engine_binary: fake_base
                .join("engines")
                .join("cuda")
                .join(expected_llama_bin),
            models_dir: fake_base.join("models"),
            model_file: fake_base.join("models").join("tier2-standard.gguf"),
            knowledge_db_path: fake_base.join("rag").join("knowledge.sqlite"),
            biblioteca_dir: fake_base.join("biblioteca"),
            kiwix_binary: fake_base
                .join("plugins")
                .join("kiwix")
                .join(expected_kiwix_bin),
            zim_dir: fake_base.join("biblioteca").join("zim"),
            maps_dir: fake_base.join("maps"),
        };
        let plan = ExecutionPlan {
            backend: ComputeBackend::Cuda,
            tier: ModelTier::Tier2Standard,
            recommended_model: "tier2-standard.gguf".to_string(),
            threads: 4,
            gpu_layers: 22,
            context_size: 4096,
            reason: "Test missing assets".to_string(),
        };

        let mut supervisor = EngineSupervisor::spawn_or_degrade(&paths, &plan);
        let status = supervisor.status();

        assert_eq!(
            status,
            EngineStatus::MissingAssets {
                expected_engine: paths.engine_binary.display().to_string(),
                expected_model: paths.model_file.display().to_string(),
            }
        );
        assert_eq!(supervisor.active_model(), None);
        assert_eq!(supervisor.active_engine(), "llama-cpp");

        supervisor.shutdown().await;
    }

    #[test]
    fn strata_and_llama_cpp_engine_args_always_bind_to_loopback_8081() {
        let plan = ExecutionPlan {
            backend: ComputeBackend::Cuda,
            tier: ModelTier::Tier2Standard,
            recommended_model: "qwen3.8-flash-next-sc117.gguf".to_string(),
            threads: 6,
            gpu_layers: 99,
            context_size: 8192,
            reason: "Test strata args".to_string(),
        };

        let strata_args = build_engine_args(
            "strata",
            &plan,
            "models/qwen3.8-flash-next-sc117.gguf",
            None,
            LLAMA_SERVER_PORT,
        );
        assert!(strata_args.contains(&"127.0.0.1".to_string()));
        assert!(strata_args.contains(&"8081".to_string()));
        assert!(strata_args.contains(&"models/qwen3.8-flash-next-sc117.gguf".to_string()));
        assert!(!strata_args.iter().any(|a| a == "0.0.0.0"));

        let vl_args = build_engine_args(
            "llama-cpp",
            &plan,
            "models/qwen3-vl-8b.gguf",
            Some("models/mmproj-qwen3-vl-8b-f16.gguf"),
            LLAMA_SERVER_PORT,
        );
        assert!(vl_args.contains(&"--mmproj".to_string()));
        assert!(vl_args.contains(&"models/mmproj-qwen3-vl-8b-f16.gguf".to_string()));
        assert!(!vl_args.iter().any(|a| a == "0.0.0.0"));

        let strata_vl_args = build_engine_args(
            "strata",
            &plan,
            "models/qwen3-vl-8b.gguf",
            Some("models/mmproj-qwen3-vl-8b-f16.gguf"),
            LLAMA_SERVER_PORT,
        );
        assert!(strata_vl_args.contains(&"--mmproj".to_string()));
        assert!(strata_vl_args.contains(&"models/mmproj-qwen3-vl-8b-f16.gguf".to_string()));
    }

    #[test]
    fn validates_mmproj_inside_models_dir_rejects_traversal_and_degrades_when_missing() {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("ark_mmproj_test_{}_{}", std::process::id(), nanos));
        let models_dir = root.join("models");
        fs::create_dir_all(&models_dir).unwrap();

        let outside = root.join("secret.gguf");
        fs::write(&outside, b"OUTSIDE").unwrap();

        let valid_mmproj = models_dir.join("mmproj-qwen3-vl-8b-instruct-f16.gguf");
        fs::write(&valid_mmproj, b"MMPROJ_DATA").unwrap();

        // 1) Válido dentro de models/
        let resolved =
            resolve_optional_mmproj(&models_dir, Some("mmproj-qwen3-vl-8b-instruct-f16.gguf"));
        assert_eq!(resolved, Some(valid_mmproj));

        // 2) Faltante -> degrada a None (solo texto sin fallar)
        assert_eq!(
            resolve_optional_mmproj(&models_dir, Some("mmproj-missing.gguf")),
            None
        );

        // 3) Rechazo estricto de path traversal
        for bad in [
            "../secret.gguf",
            "..\\secret.gguf",
            "sub/mmproj.gguf",
            "C:\\mmproj.gguf",
            ".",
            "..",
            "mmproj\0.gguf",
            "   ",
        ] {
            assert_eq!(
                resolve_optional_mmproj(&models_dir, Some(bad)),
                None,
                "{bad}"
            );
        }

        let _ = fs::remove_dir_all(&root);
    }
}
