//! Benchmark local 100 % offline y de solo lectura (lectura secuencial USB/datos + latencia RAG híbrido).

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex as StdMutex;
use std::time::{Duration, Instant};

use rag_engine::KnowledgeBase;
use serde::{Deserialize, Serialize};

use crate::session_rag::SessionRagStore;

const READ_BUF_BYTES: usize = 64 * 1024;
const MAX_SEQUENTIAL_READ_BYTES: u64 = 32 * 1024 * 1024;
const MAX_SEQUENTIAL_READ_BUDGET: Duration = Duration::from_millis(450);
const MAX_SMALL_DATASET_PASSES: usize = 16;
const BENCHMARK_TOP_K: usize = 6;

const BENCHMARK_QUERIES: &[&str] = &[
    "protocolo agua seguridad temperatura",
    "sistema energia baterias diagnostico",
    "manual referencia procedimiento tecnico",
    "primeros auxilios atencion emergencia",
    "configuracion red local aislamiento",
];

/// Resultado devuelto por `POST /api/benchmark`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResponse {
    /// Velocidad de lectura secuencial medida en MB/s (`MiB/s`, solo lectura).
    pub usb_read_mb_per_sec: f64,
    /// Total de bytes leídos durante la prueba secuencial.
    pub usb_read_bytes: u64,
    /// Duración de la prueba de lectura secuencial en milisegundos.
    pub usb_read_elapsed_ms: f64,
    /// Cantidad de archivos del directorio de datos muestreados.
    pub sampled_files: usize,
    /// Origen de los archivos leídos (`"usb_data"`, `"launcher_binary"` o `"empty"`).
    pub read_source: String,
    /// Latencia promedio por consulta híbrida (`FTS5 + Vector RRF`) en milisegundos.
    pub rag_hybrid_avg_ms: f64,
    /// Cantidad de consultas híbridas ejecutadas en la medición.
    pub rag_queries_run: usize,
    /// Índice RAG medido (`"usb"`, `"session"` o `"ram_probe"`).
    pub rag_source: String,
}

/// Ejecuta el benchmark local sin escribir ningún byte en el medio portable.
pub fn run_local_benchmark(
    base_dir: &Path,
    usb_kb: &StdMutex<Option<KnowledgeBase>>,
    session_rag: &StdMutex<SessionRagStore>,
) -> BenchmarkResponse {
    let (usb_read_mb_per_sec, usb_read_bytes, usb_read_elapsed_ms, sampled_files, read_source) =
        measure_sequential_read(base_dir);

    let (rag_hybrid_avg_ms, rag_queries_run, rag_source) =
        measure_rag_hybrid_latency(usb_kb, session_rag);

    BenchmarkResponse {
        usb_read_mb_per_sec,
        usb_read_bytes,
        usb_read_elapsed_ms,
        sampled_files,
        read_source,
        rag_hybrid_avg_ms,
        rag_queries_run,
        rag_source,
    }
}

fn measure_sequential_read(base_dir: &Path) -> (f64, u64, f64, usize, String) {
    let mut candidate_files = collect_readable_files(base_dir);
    let mut source_label = "usb_data".to_string();

    if candidate_files.is_empty() {
        if let Ok(exe_path) = std::env::current_exe()
            && exe_path.is_file()
        {
            candidate_files.push(exe_path);
            source_label = "launcher_binary".to_string();
        } else {
            return (0.0, 0, 0.0, 0, "empty".to_string());
        }
    }

    let sampled_files = candidate_files.len();
    let mut buf = vec![0u8; READ_BUF_BYTES];
    let mut total_bytes: u64 = 0;
    let started = Instant::now();

    for pass in 0..MAX_SMALL_DATASET_PASSES {
        let mut bytes_this_pass: u64 = 0;

        for file_path in &candidate_files {
            let Ok(mut file) = File::open(file_path) else {
                continue;
            };
            while let Ok(n) = file.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let n_u64 = u64::try_from(n).unwrap_or(0);
                total_bytes = total_bytes.saturating_add(n_u64);
                bytes_this_pass = bytes_this_pass.saturating_add(n_u64);

                if total_bytes >= MAX_SEQUENTIAL_READ_BYTES
                    || started.elapsed() >= MAX_SEQUENTIAL_READ_BUDGET
                {
                    break;
                }
            }

            if total_bytes >= MAX_SEQUENTIAL_READ_BYTES
                || started.elapsed() >= MAX_SEQUENTIAL_READ_BUDGET
            {
                break;
            }
        }

        if bytes_this_pass == 0
            || total_bytes >= 2 * 1024 * 1024
            || started.elapsed() >= Duration::from_millis(40)
            || pass + 1 == MAX_SMALL_DATASET_PASSES
        {
            break;
        }
    }

    let elapsed = started.elapsed();
    let elapsed_secs = elapsed.as_secs_f64();
    let elapsed_ms = round2(elapsed_secs * 1_000.0);

    if total_bytes == 0 || elapsed_secs <= 0.0 {
        return (0.0, total_bytes, elapsed_ms, sampled_files, source_label);
    }

    #[allow(clippy::cast_precision_loss)]
    let mib_read = (total_bytes as f64) / (1024.0 * 1024.0);
    let mb_per_sec = round2(mib_read / elapsed_secs);

    (
        mb_per_sec,
        total_bytes,
        elapsed_ms,
        sampled_files,
        source_label,
    )
}

fn collect_readable_files(base_dir: &Path) -> Vec<PathBuf> {
    if !base_dir.is_dir() {
        return Vec::new();
    }

    let mut files = Vec::new();
    // Priorizar base SQLite, modelos y biblioteca para medir velocidad real de lectura secuencial del USB
    for sub in ["rag", "models", "biblioteca", "engines"] {
        collect_files_bounded(&base_dir.join(sub), 0, 2, &mut files, 32);
    }
    if files.is_empty() {
        collect_files_bounded(base_dir, 0, 1, &mut files, 16);
    }
    files
}

fn collect_files_bounded(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    acc: &mut Vec<PathBuf>,
    max_files: usize,
) {
    if depth > max_depth || acc.len() >= max_files || !dir.is_dir() {
        return;
    }

    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };

    let mut entries: Vec<PathBuf> = read_dir
        .filter_map(Result::ok)
        .filter_map(|e| {
            let ft = e.file_type().ok()?;
            if ft.is_symlink() {
                None
            } else {
                Some(e.path())
            }
        })
        .collect();
    entries.sort();

    for path in entries {
        if acc.len() >= max_files {
            break;
        }
        if path.is_file() {
            let len = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            if len > 0 {
                acc.push(path);
            }
        } else if path.is_dir() && depth < max_depth {
            collect_files_bounded(&path, depth + 1, max_depth, acc, max_files);
        }
    }
}

fn measure_rag_hybrid_latency(
    usb_kb: &StdMutex<Option<KnowledgeBase>>,
    session_rag: &StdMutex<SessionRagStore>,
) -> (f64, usize, String) {
    // 1) Medir sobre knowledge.sqlite permanente si está disponible
    {
        let guard = usb_kb
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(ref kb) = *guard {
            let (avg_ms, count) = run_hybrid_probe_loop(kb);
            return (avg_ms, count, "usb".to_string());
        }
    }

    // 2) Si no hay DB en USB pero hay documentos cargados en la sesión en RAM, medir sobre `:memory:`
    {
        let guard = session_rag
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !guard.is_empty() {
            let (avg_ms, count) = run_hybrid_probe_loop(guard.knowledge_base());
            return (avg_ms, count, "session".to_string());
        }
    }

    // 3) Fallback sintético en memoria RAM para reportar latencia real del motor FTS5 + Vector 256d
    if let Ok(mut probe_kb) = KnowledgeBase::open_in_memory() {
        let _ = probe_kb.ingest_bytes(
            "probe_energia.md",
            "probe/probe_energia.md",
            "Sistema eléctrico aislado con banco de baterías y diagnóstico de tensión nominal."
                .as_bytes(),
        );
        let _ = probe_kb.ingest_bytes(
            "probe_protocolo.md",
            "probe/probe_protocolo.md",
            "Manual técnico de referencia y procedimiento operativo de seguridad local.".as_bytes(),
        );
        let (avg_ms, count) = run_hybrid_probe_loop(&probe_kb);
        return (avg_ms, count, "ram_probe".to_string());
    }

    (0.0, 0, "unavailable".to_string())
}

fn run_hybrid_probe_loop(kb: &KnowledgeBase) -> (f64, usize) {
    let started = Instant::now();
    let mut executed: usize = 0;

    for query in BENCHMARK_QUERIES {
        if kb.search_hybrid(query, BENCHMARK_TOP_K).is_ok() {
            executed += 1;
        }
    }

    if executed == 0 {
        return (0.0, 0);
    }

    #[allow(clippy::cast_precision_loss)]
    let avg_ms = (started.elapsed().as_secs_f64() * 1_000.0) / (executed as f64);
    (round3(avg_ms), executed)
}

fn round2(val: f64) -> f64 {
    if !val.is_finite() || val < 0.0 {
        0.0
    } else {
        (val * 100.0).round() / 100.0
    }
}

fn round3(val: f64) -> f64 {
    if !val.is_finite() || val < 0.0 {
        0.0
    } else {
        (val * 1_000.0).round() / 1_000.0
    }
}
