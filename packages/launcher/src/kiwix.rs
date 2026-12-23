//! Supervisión opcional del servidor local `kiwix-serve` para enciclopedias `.zim` 100 % offline.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::{Deserialize, Serialize};
use tokio::process::{Child, Command};

use crate::paths::{RuntimePaths, discover_zim_files};

/// Puerto local fijo en loopback para `kiwix-serve` (nunca expuesto directamente a la LAN).
pub const KIWIX_SERVER_PORT: u16 = 8082;

/// Estado observable del subsistema opcional de enciclopedias ZIM (`kiwix-serve`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum KiwixStatus {
    Ready {
        zim_count: usize,
        files: Vec<String>,
    },
    NotConfigured,
}

/// Construye los argumentos CLI para `kiwix-serve`, forzando enlace exclusivo en `127.0.0.1`.
pub fn build_kiwix_serve_args(port: u16, zim_files: &[PathBuf]) -> Vec<String> {
    let mut args = Vec::with_capacity(4 + zim_files.len());
    args.push("--address".to_string());
    args.push("127.0.0.1".to_string());
    args.push("--port".to_string());
    args.push(port.to_string());

    for zim in zim_files {
        args.push(zim.to_string_lossy().into_owned());
    }

    args
}

/// Supervisor del subproceso opcional `kiwix-serve`, protegido por `Arc<tokio::sync::Mutex<Self>>`.
pub struct KiwixSupervisor {
    status: KiwixStatus,
    child: Option<Child>,
}

impl KiwixSupervisor {
    /// Inicia `kiwix-serve` en `127.0.0.1:8082` si existen tanto el binario como al menos un `.zim`;
    /// de lo contrario degrada limpiamente a [`KiwixStatus::NotConfigured`].
    pub fn spawn_or_degrade(paths: &RuntimePaths) -> Self {
        let zim_files = discover_zim_files(&paths.zim_dir);
        let (status, child) = Self::spawn_process(&paths.base_dir, &paths.kiwix_binary, &zim_files);

        Self { status, child }
    }

    #[cfg(test)]
    pub fn new_ready_for_test(files: Vec<String>) -> Self {
        Self {
            status: KiwixStatus::Ready {
                zim_count: files.len(),
                files,
            },
            child: None,
        }
    }

    /// Devuelve el estado actual de `kiwix-serve`, degradando a `NotConfigured` si el proceso terminó.
    pub fn status(&mut self) -> KiwixStatus {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(Some(exit_status)) => {
                    tracing::warn!(
                        status = %exit_status,
                        "El subproceso opcional kiwix-serve finalizó; degradando a NotConfigured"
                    );
                    self.status = KiwixStatus::NotConfigured;
                    self.child = None;
                }
                Ok(None) => {}
                Err(err) => {
                    tracing::warn!(
                        error = %err,
                        "No se pudo consultar el estado de kiwix-serve; degradando a NotConfigured"
                    );
                    self.status = KiwixStatus::NotConfigured;
                    self.child = None;
                }
            }
        }

        self.status.clone()
    }

    /// Detiene limpiamente el subproceso `kiwix-serve` activo al cerrar `launcher` o recibir `Ctrl+C`.
    pub async fn shutdown(&mut self) {
        self.status = KiwixStatus::NotConfigured;
        if let Some(mut child) = self.child.take() {
            tracing::info!("Deteniendo subproceso kiwix-serve...");
            if let Err(err) = child.kill().await {
                tracing::debug!(error = %err, "Aviso al enviar señal de cierre a kiwix-serve");
            }
            let _ = child.wait().await;
            tracing::info!("Subproceso kiwix-serve finalizado limpiamente.");
        }
    }

    fn spawn_process(
        base_dir: &Path,
        kiwix_binary: &Path,
        zim_files: &[PathBuf],
    ) -> (KiwixStatus, Option<Child>) {
        if !kiwix_binary.is_file() || zim_files.is_empty() {
            tracing::info!(
                kiwix_binary = %kiwix_binary.display(),
                binary_exists = kiwix_binary.is_file(),
                zim_found = zim_files.len(),
                "Plugin opcional Kiwix no configurado; continuando sin enciclopedia ZIM"
            );
            return (KiwixStatus::NotConfigured, None);
        }

        let filenames: Vec<String> = zim_files
            .iter()
            .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_string))
            .collect();

        let args = build_kiwix_serve_args(KIWIX_SERVER_PORT, zim_files);
        let spawn_res = Command::new(kiwix_binary)
            .args(&args)
            .current_dir(base_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn();

        match spawn_res {
            Ok(child) => {
                tracing::info!(
                    port = KIWIX_SERVER_PORT,
                    zim_count = filenames.len(),
                    "Servidor local kiwix-serve iniciado en 127.0.0.1"
                );
                (
                    KiwixStatus::Ready {
                        zim_count: filenames.len(),
                        files: filenames,
                    },
                    Some(child),
                )
            }
            Err(err) => {
                tracing::warn!(
                    error = %err,
                    binary = %kiwix_binary.display(),
                    "No se pudo ejecutar kiwix-serve; degradando limpiamente a NotConfigured"
                );
                (KiwixStatus::NotConfigured, None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    #[test]
    fn kiwix_args_always_bind_strictly_to_loopback_8082() {
        let zims = vec![
            PathBuf::from("biblioteca/zim/wikipedia_es_medicine.zim"),
            PathBuf::from("biblioteca/zim/wikibooks_es.zim"),
        ];
        let args = build_kiwix_serve_args(KIWIX_SERVER_PORT, &zims);

        assert_eq!(args[0], "--address");
        assert_eq!(args[1], "127.0.0.1");
        assert_eq!(args[2], "--port");
        assert_eq!(args[3], "8082");
        assert_eq!(args.len(), 6);
        assert!(!args.iter().any(|a| a == "0.0.0.0"));
    }

    #[tokio::test]
    async fn degrades_to_not_configured_when_binary_or_zim_is_missing() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temp_root = std::env::temp_dir().join(format!(
            "ark_kiwix_degrade_test_{}_{}",
            std::process::id(),
            nanos
        ));
        let zim_dir = temp_root.join("biblioteca").join("zim");
        fs::create_dir_all(&zim_dir).unwrap();

        let paths = RuntimePaths {
            base_dir: temp_root.clone(),
            engine_binary: temp_root.join("engines/cpu-avx2/llama-server"),
            models_dir: temp_root.join("models"),
            model_file: temp_root.join("models/tier2-standard.gguf"),
            knowledge_db_path: temp_root.join("rag/knowledge.sqlite"),
            biblioteca_dir: temp_root.join("biblioteca"),
            kiwix_binary: temp_root.join("plugins/kiwix/kiwix-serve"),
            zim_dir: zim_dir.clone(),
            maps_dir: temp_root.join("maps"),
        };

        // Caso 1: ni binario ni .zim
        let mut sup_empty = KiwixSupervisor::spawn_or_degrade(&paths);
        assert_eq!(sup_empty.status(), KiwixStatus::NotConfigured);
        sup_empty.shutdown().await;

        // Caso 2: existe un .zim pero falta kiwix-serve
        fs::write(zim_dir.join("wikimed_es.zim"), b"ZIM_DUMMY").unwrap();
        let mut sup_no_bin = KiwixSupervisor::spawn_or_degrade(&paths);
        assert_eq!(sup_no_bin.status(), KiwixStatus::NotConfigured);
        sup_no_bin.shutdown().await;

        let _ = fs::remove_dir_all(&temp_root);
    }
}
