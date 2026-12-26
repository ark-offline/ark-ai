//! Asistente visual local (Web Wizard) zero-CLI para `usb-builder`.
//! Opera sobre `127.0.0.1` usando únicamente `std::net` (sin `tokio`, sin `axum`, sin CDNs).

use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::packager::{run_pack, run_verify};
use crate::presets::{UsbPreset, run_init_preset};

/// Interfaz web minimalista oscura del asistente, 100 % embebida y libre de URLs externas.
pub const WIZARD_INDEX_HTML: &str = include_str!("../assets/index.html");
/// Estilos minimalistas oscuros coherentes con `launcher` (`#0f0f10`).
pub const WIZARD_STYLES_CSS: &str = include_str!("../assets/styles.css");
/// Lógica del asistente en 4 pasos en JS puro.
pub const WIZARD_APP_JS: &str = include_str!("../assets/app.js");

/// Favicon SVG del zorro minimalista de Ark embebido sin referencias externas.
pub const WIZARD_FAVICON_SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 512 512\">\
<rect width=\"512\" height=\"512\" rx=\"112\" fill=\"#0f0f10\"/>\
<path fill=\"#f4f4f5\" d=\"M86.3 107.9Q88 88 103.7 100.4L184.3 163.6Q200 176 220 176H292Q312 176 327.7 163.6L408.3 100.4Q424 88 425.7 107.9L438.3 252.1Q440 272 424.9 285.1L271.1 418.9Q256 432 240.9 418.9L87.1 285.1Q72 272 73.7 252.1Z\"/>\
<path fill=\"#a1a1aa\" d=\"M82.6 281.2Q72 272 85.6 275.4L186.4 300.6Q200 304 205.6 316.8L250.4 419.2Q256 432 245.4 422.8Z\"/>\
<path fill=\"#a1a1aa\" d=\"M429.4 281.2Q440 272 426.4 275.4L325.6 300.6Q312 304 306.4 316.8L261.6 419.2Q256 432 266.6 422.8Z\"/>\
<circle cx=\"256\" cy=\"400\" r=\"22\" fill=\"#0f0f10\"/></svg>";

const MAX_HTTP_HEADER_BYTES: usize = 32 * 1024;
const MAX_HTTP_BODY_BYTES: usize = 1024 * 1024;

/// Información descriptiva de un preset devuelta en `GET /api/wizard/presets`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardPresetInfo {
    pub slug: String,
    pub title: String,
    pub recommended_usb_size: String,
    pub default_persona: String,
    pub docs: Vec<String>,
    pub models: Vec<String>,
    pub maps: Vec<String>,
    pub zims: Vec<String>,
}

/// Unidad o punto de montaje detectado en el sistema anfitrión (`GET /api/wizard/volumes`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VolumeInfo {
    pub path: String,
    pub label: String,
    pub is_system: bool,
}

/// Respuesta de `GET /api/wizard/volumes`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumesResponse {
    pub volumes: Vec<VolumeInfo>,
    pub default_launcher_path: Option<String>,
    pub platform: String,
}

/// Solicitud recibida en `POST /api/wizard/build`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WizardBuildRequest {
    pub preset: String,
    pub dest_dir: String,
    #[serde(default)]
    pub launcher_path: Option<String>,
    #[serde(default)]
    pub docs_paths: Vec<String>,
    #[serde(default)]
    pub maps_paths: Vec<String>,
    #[serde(default)]
    pub zim_paths: Vec<String>,
    #[serde(default)]
    pub model_path: Option<String>,
    #[serde(default)]
    pub engine_path: Option<String>,
    #[serde(default)]
    pub engine_backend: Option<String>,
}

/// Estado individual de cada paso en el flujo `init -> copy -> pack -> verify`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WizardStepStatus {
    pub id: String,
    pub label: String,
    pub status: String, // "pending" | "running" | "done" | "error"
    pub detail: String,
}

/// Instantánea en tiempo real de `GET /api/wizard/job`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardJobSnapshot {
    pub state: String, // "idle" | "running" | "done" | "error"
    pub current_step: usize,
    pub steps: Vec<WizardStepStatus>,
    pub logs: Vec<String>,
    pub dest_dir: Option<String>,
    pub checksums_path: Option<String>,
    pub verified_files: Option<usize>,
    pub indexed_docs: Option<usize>,
    pub error: Option<String>,
}

impl Default for WizardJobSnapshot {
    fn default() -> Self {
        Self {
            state: "idle".to_string(),
            current_step: 0,
            steps: default_build_steps(),
            logs: Vec::new(),
            dest_dir: None,
            checksums_path: None,
            verified_files: None,
            indexed_docs: None,
            error: None,
        }
    }
}

/// Estado compartido del servidor local del asistente.
#[derive(Clone)]
pub struct WizardState {
    pub job: Arc<Mutex<WizardJobSnapshot>>,
    pub shutdown: Arc<AtomicBool>,
}

impl WizardState {
    pub fn new() -> Self {
        Self {
            job: Arc::new(Mutex::new(WizardJobSnapshot::default())),
            shutdown: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl Default for WizardState {
    fn default() -> Self {
        Self::new()
    }
}

fn default_build_steps() -> Vec<WizardStepStatus> {
    vec![
        WizardStepStatus {
            id: "init".to_string(),
            label: "Preparar estructura (init)".to_string(),
            status: "pending".to_string(),
            detail: "Pendiente".to_string(),
        },
        WizardStepStatus {
            id: "content".to_string(),
            label: "Incorporar contenido seleccionado".to_string(),
            status: "pending".to_string(),
            detail: "Pendiente".to_string(),
        },
        WizardStepStatus {
            id: "pack".to_string(),
            label: "Empaquetar e indexar (pack)".to_string(),
            status: "pending".to_string(),
            detail: "Pendiente".to_string(),
        },
        WizardStepStatus {
            id: "verify".to_string(),
            label: "Verificar integridad SHA-256 (verify)".to_string(),
            status: "pending".to_string(),
            detail: "Pendiente".to_string(),
        },
    ]
}

/// Devuelve la lista de presets (`dev`, `survival`, `medical`, `custom`) para el paso 1 del wizard.
pub fn list_wizard_presets() -> Vec<WizardPresetInfo> {
    let mut list: Vec<WizardPresetInfo> = UsbPreset::ALL
        .iter()
        .map(|p| WizardPresetInfo {
            slug: p.slug().to_string(),
            title: p.title().to_string(),
            recommended_usb_size: p.recommended_usb_size().to_string(),
            default_persona: p.default_persona().to_string(),
            docs: p.recommended_docs().iter().map(|s| s.to_string()).collect(),
            models: p
                .recommended_models()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            maps: p.recommended_maps().iter().map(|s| s.to_string()).collect(),
            zims: p.recommended_zims().iter().map(|s| s.to_string()).collect(),
        })
        .collect();

    list.push(WizardPresetInfo {
        slug: "custom".to_string(),
        title: "Configuración personalizada".to_string(),
        recommended_usb_size: "Según los archivos seleccionados (16 GB – 128 GB)".to_string(),
        default_persona: "Configurable desde launcher (RAG, Código, Médica o Libre)".to_string(),
        docs: vec![
            "Elegí manualmente tus carpetas o archivos .pdf, .md y .txt en el paso siguiente."
                .to_string(),
        ],
        models: vec![
            "Opcional: seleccioná cualquier modelo .gguf compatible y su binario llama-server."
                .to_string(),
        ],
        maps: vec!["Opcional: incluí uno o varios mapas regionales .pmtiles v3.".to_string()],
        zims: vec![
            "Opcional: incluí enciclopedias .zim para usar junto a kiwix-serve.".to_string(),
        ],
    });

    list
}

/// Detecta unidades y volúmenes montados localmente de forma portable en Windows, Linux y macOS.
pub fn detect_mounted_volumes() -> Vec<VolumeInfo> {
    let mut volumes = Vec::new();

    #[cfg(target_os = "windows")]
    {
        for letter in b'C'..=b'Z' {
            let root = format!("{}:\\", letter as char);
            let p = Path::new(&root);
            if fs::metadata(p).is_ok() {
                let is_system = letter == b'C';
                let label = if is_system {
                    format!("Disco local ({letter_ch}:)", letter_ch = letter as char)
                } else {
                    format!("Unidad ({letter_ch}:)", letter_ch = letter as char)
                };
                volumes.push(VolumeInfo {
                    path: root,
                    label,
                    is_system,
                });
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(entries) = fs::read_dir("/Volumes") {
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.is_dir() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let is_system = name.eq_ignore_ascii_case("Macintosh HD");
                    volumes.push(VolumeInfo {
                        path: path.to_string_lossy().to_string(),
                        label: name,
                        is_system,
                    });
                }
            }
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for root in ["/media", "/run/media", "/mnt"] {
            let root_path = Path::new(root);
            let Ok(entries) = fs::read_dir(root_path) else {
                continue;
            };
            for entry in entries.filter_map(Result::ok) {
                let p = entry.path();
                if !p.is_dir() {
                    continue;
                }
                if root == "/media" || root == "/run/media" {
                    let mut had_child_dir = false;
                    if let Ok(sub_entries) = fs::read_dir(&p) {
                        for sub in sub_entries.filter_map(Result::ok) {
                            let sp = sub.path();
                            if sp.is_dir() {
                                had_child_dir = true;
                                volumes.push(VolumeInfo {
                                    path: sp.to_string_lossy().to_string(),
                                    label: sub.file_name().to_string_lossy().to_string(),
                                    is_system: false,
                                });
                            }
                        }
                    }
                    if !had_child_dir {
                        volumes.push(VolumeInfo {
                            path: p.to_string_lossy().to_string(),
                            label: entry.file_name().to_string_lossy().to_string(),
                            is_system: false,
                        });
                    }
                } else {
                    volumes.push(VolumeInfo {
                        path: p.to_string_lossy().to_string(),
                        label: entry.file_name().to_string_lossy().to_string(),
                        is_system: false,
                    });
                }
            }
        }
    }

    volumes.sort_by(|a, b| {
        a.is_system
            .cmp(&b.is_system)
            .then_with(|| a.path.cmp(&b.path))
    });
    volumes
}

/// Busca `launcher[.exe]` junto al ejecutable actual de `usb-builder` para autocompletar el wizard.
pub fn find_sibling_launcher() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let parent = exe.parent()?;
    let name = if cfg!(target_os = "windows") {
        "launcher.exe"
    } else {
        "launcher"
    };
    let candidate = parent.join(name);
    if candidate.is_file() {
        Some(candidate.to_string_lossy().to_string())
    } else {
        None
    }
}

/// Abre la URL local en el navegador predeterminado del SO, ignorando errores en entornos headless.
pub fn open_local_browser(url: &str) {
    #[cfg(target_os = "windows")]
    let result = Command::new("cmd")
        .args(["/C", "start", "", url])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(target_os = "macos")]
    let result = Command::new("open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(target_os = "linux")]
    let result = Command::new("xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    let result: std::io::Result<std::process::Child> = Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "apertura automática no soportada",
    ));

    if let Err(err) = result {
        eprintln!(
            "Aviso: no se pudo abrir el navegador automáticamente ({err}); abrí manualmente {url}"
        );
    }
}

/// Inicia el asistente visual local en `127.0.0.1:<port>` (o puerto libre si está ocupado).
pub fn run_wizard_server(preferred_port: u16, no_open: bool) -> Result<()> {
    let listener = match TcpListener::bind(("127.0.0.1", preferred_port)) {
        Ok(l) => l,
        Err(_) => TcpListener::bind(("127.0.0.1", 0))
            .context("No se pudo enlazar el servidor local del asistente en 127.0.0.1")?,
    };
    let local_addr = listener
        .local_addr()
        .context("No se pudo leer la dirección local del asistente")?;
    let url = format!("http://{local_addr}");
    listener
        .set_nonblocking(true)
        .context("No se pudo configurar modo no bloqueante en el servidor del asistente")?;

    println!("ark-ai USB Wizard disponible en {url} (cerrá desde la interfaz o con Ctrl+C)");
    if !no_open {
        open_local_browser(&url);
    }

    let state = WizardState::new();
    while !state.shutdown.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _peer)) => {
                let st = state.clone();
                thread::spawn(move || {
                    let _ = handle_connection(stream, &st);
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(50));
            }
            Err(_) => {
                thread::sleep(Duration::from_millis(50));
            }
        }
    }

    // Breve espera para asegurar que la respuesta HTTP de /api/wizard/shutdown llegue al navegador.
    thread::sleep(Duration::from_millis(120));
    println!("ark-ai USB Wizard detenido limpiamente.");
    Ok(())
}

/// Despacha una solicitud HTTP local (también reutilizable desde tests unitarios sin socket externo).
pub fn dispatch_request(
    method: &str,
    path: &str,
    body: &[u8],
    state: &WizardState,
) -> (u16, &'static str, Vec<u8>) {
    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => (
            200,
            "text/html; charset=utf-8",
            WIZARD_INDEX_HTML.as_bytes().to_vec(),
        ),
        ("GET", "/assets/styles.css") => (
            200,
            "text/css; charset=utf-8",
            WIZARD_STYLES_CSS.as_bytes().to_vec(),
        ),
        ("GET", "/assets/app.js") => (
            200,
            "application/javascript; charset=utf-8",
            WIZARD_APP_JS.as_bytes().to_vec(),
        ),
        ("GET", "/favicon.ico") => (
            200,
            "image/svg+xml; charset=utf-8",
            WIZARD_FAVICON_SVG.as_bytes().to_vec(),
        ),
        ("GET", "/api/wizard/presets") => {
            let payload = json!({ "presets": list_wizard_presets() });
            json_response(200, &payload)
        }
        ("GET", "/api/wizard/volumes") => {
            let payload = VolumesResponse {
                volumes: detect_mounted_volumes(),
                default_launcher_path: find_sibling_launcher(),
                platform: std::env::consts::OS.to_string(),
            };
            json_response(200, &payload)
        }
        ("GET", "/api/wizard/job") => {
            let snap = state
                .job
                .lock()
                .map(|g| g.clone())
                .unwrap_or_else(|poisoned| poisoned.into_inner().clone());
            json_response(200, &snap)
        }
        ("POST", "/api/wizard/build") => match serde_json::from_slice::<WizardBuildRequest>(body) {
            Err(err) => json_response(
                400,
                &json!({ "error": format!("Solicitud JSON inválida: {err}") }),
            ),
            Ok(req) => match start_wizard_build_job(req, state) {
                Ok(snap) => json_response(202, &snap),
                Err((code, msg)) => json_response(code, &json!({ "error": msg })),
            },
        },
        ("POST", "/api/wizard/shutdown") => {
            state.shutdown.store(true, Ordering::SeqCst);
            json_response(200, &json!({ "status": "closing" }))
        }
        _ => json_response(404, &json!({ "error": "Ruta no encontrada" })),
    }
}

fn json_response<T: Serialize>(status: u16, value: &T) -> (u16, &'static str, Vec<u8>) {
    let bytes = serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec());
    (status, "application/json; charset=utf-8", bytes)
}

fn handle_connection(mut stream: TcpStream, state: &WizardState) -> Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let mut buffer = Vec::with_capacity(4096);
    let mut temp = [0u8; 4096];
    let header_end = loop {
        let n = stream.read(&mut temp)?;
        if n == 0 {
            return Ok(());
        }
        buffer.extend_from_slice(&temp[..n]);
        if let Some(pos) = find_double_crlf(&buffer) {
            break pos;
        }
        if buffer.len() > MAX_HTTP_HEADER_BYTES {
            let resp = format_http_response(431, "text/plain; charset=utf-8", b"Header too large");
            let _ = stream.write_all(&resp);
            return Ok(());
        }
    };

    let head_str = String::from_utf8_lossy(&buffer[..header_end]).into_owned();
    let mut lines = head_str.split("\r\n");
    let Some(request_line) = lines.next() else {
        return Ok(());
    };
    let mut parts = request_line.split_whitespace();
    let (Some(method_raw), Some(raw_target)) = (parts.next(), parts.next()) else {
        return Ok(());
    };
    let method = method_raw.to_string();
    let path = raw_target
        .split('?')
        .next()
        .unwrap_or(raw_target)
        .to_string();

    let mut content_length: usize = 0;
    for line in lines {
        if let Some((name, val)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            content_length = val.trim().parse::<usize>().unwrap_or(0);
        }
    }

    if content_length > MAX_HTTP_BODY_BYTES {
        let resp = format_http_response(
            413,
            "application/json; charset=utf-8",
            br#"{"error":"Payload demasiado grande"}"#,
        );
        let _ = stream.write_all(&resp);
        return Ok(());
    }

    let body_start = header_end + 4;
    while buffer.len() < body_start + content_length {
        let n = stream.read(&mut temp)?;
        if n == 0 {
            break;
        }
        buffer.extend_from_slice(&temp[..n]);
    }

    let end = (body_start + content_length).min(buffer.len());
    let body = &buffer[body_start..end];
    let (status, content_type, resp_body) = dispatch_request(&method, &path, body, state);
    let response_bytes = format_http_response(status, content_type, &resp_body);
    let _ = stream.write_all(&response_bytes);
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Both);
    Ok(())
}

fn find_double_crlf(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn format_http_response(status: u16, content_type: &str, body: &[u8]) -> Vec<u8> {
    let reason = match status {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        404 => "Not Found",
        409 => "Conflict",
        413 => "Payload Too Large",
        431 => "Request Header Fields Too Large",
        _ => "Internal Server Error",
    };

    let header = format!(
        "HTTP/1.1 {status} {reason}\r\n\
Content-Type: {content_type}\r\n\
Content-Length: {}\r\n\
Cache-Control: no-store\r\n\
X-Content-Type-Options: nosniff\r\n\
Connection: close\r\n\r\n",
        body.len()
    );
    let mut out = Vec::with_capacity(header.len() + body.len());
    out.extend_from_slice(header.as_bytes());
    out.extend_from_slice(body);
    out
}

fn start_wizard_build_job(
    req: WizardBuildRequest,
    state: &WizardState,
) -> std::result::Result<WizardJobSnapshot, (u16, String)> {
    start_build_job_with_notifier(req, Arc::clone(&state.job), || {})
}

/// Inicia el pipeline `init -> contenido -> pack -> verify` en segundo plano e invoca
/// `on_update` en cada transición para repintar UIs nativas sin polling.
pub fn start_build_job_with_notifier<F>(
    req: WizardBuildRequest,
    job_arc: Arc<Mutex<WizardJobSnapshot>>,
    on_update: F,
) -> std::result::Result<WizardJobSnapshot, (u16, String)>
where
    F: Fn() + Send + Sync + 'static,
{
    let dest_trimmed = req.dest_dir.trim();
    if dest_trimmed.is_empty() {
        return Err((
            400,
            "Indicá una carpeta o unidad de destino para crear el USB.".to_string(),
        ));
    }

    let preset_slug = req.preset.trim().to_ascii_lowercase();
    if !matches!(
        preset_slug.as_str(),
        "dev" | "survival" | "medical" | "custom"
    ) {
        return Err((
            400,
            format!(
                "Perfil inválido `{}`. Valores permitidos: dev, survival, medical, custom.",
                req.preset
            ),
        ));
    }

    let snapshot = {
        let mut guard = job_arc
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if guard.state == "running" {
            return Err((
                409,
                "Ya hay una construcción USB en curso. Esperá a que finalice.".to_string(),
            ));
        }

        let mut next = WizardJobSnapshot {
            state: "running".to_string(),
            current_step: 1,
            steps: default_build_steps(),
            logs: vec![format!("Iniciando flujo para perfil `{preset_slug}`...")],
            dest_dir: Some(dest_trimmed.to_string()),
            checksums_path: None,
            verified_files: None,
            indexed_docs: None,
            error: None,
        };
        if let Some(s) = next.steps.get_mut(0) {
            s.status = "running".to_string();
            s.detail = "Creando estructura temporal de staging...".to_string();
        }
        *guard = next.clone();
        next
    };
    on_update();

    let notifier = Arc::new(on_update);
    thread::spawn(move || {
        let cb = Arc::clone(&notifier);
        let notify_fn = move || cb();
        if let Err(err) = execute_build_pipeline(req, &job_arc, &notify_fn) {
            {
                let mut guard = job_arc
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let err_text = format!("{err:#}");
                let cur = guard.current_step.saturating_sub(1);
                if let Some(step) = guard.steps.get_mut(cur) {
                    step.status = "error".to_string();
                    step.detail = err_text.clone();
                }
                guard.logs.push(format!("ERROR: {err_text}"));
                guard.state = "error".to_string();
                guard.error = Some(err_text);
            }
            notifier();
        }
    });

    Ok(snapshot)
}

fn update_job<F: FnOnce(&mut WizardJobSnapshot)>(
    job_arc: &Arc<Mutex<WizardJobSnapshot>>,
    on_update: &dyn Fn(),
    f: F,
) {
    {
        let mut guard = job_arc
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        f(&mut guard);
    }
    on_update();
}

fn execute_build_pipeline(
    req: WizardBuildRequest,
    job_arc: &Arc<Mutex<WizardJobSnapshot>>,
    on_update: &dyn Fn(),
) -> Result<()> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let staging_dir = std::env::temp_dir().join(format!(
        "ark_usb_wizard_stage_{}_{}",
        std::process::id(),
        nanos
    ));
    let _cleanup = TempStagingGuard {
        path: staging_dir.clone(),
    };

    // Paso 1: init (estructura limpia + catalog.toml + README_USB.txt)
    let preset_slug = req.preset.trim().to_ascii_lowercase();
    let chosen_preset = match preset_slug.as_str() {
        "dev" => Some(UsbPreset::Dev),
        "survival" => Some(UsbPreset::Survival),
        "medical" => Some(UsbPreset::Medical),
        _ => None,
    };

    if let Some(preset) = chosen_preset {
        let init_rep = run_init_preset(preset, &staging_dir)?;
        update_job(job_arc, on_update, |j| {
            j.logs.push(format!(
                "init OK -> perfil `{}` creado en staging temporal",
                init_rep.preset.slug()
            ));
        });
    } else {
        for sub in ["docs", "models", "engines", "maps", "zim"] {
            fs::create_dir_all(staging_dir.join(sub))?;
        }
        update_job(job_arc, on_update, |j| {
            j.logs
                .push("init OK -> estructura personalizada creada en staging temporal".to_string());
        });
    }

    update_job(job_arc, on_update, |j| {
        if let Some(s) = j.steps.get_mut(0) {
            s.status = "done".to_string();
            s.detail = "Estructura creada".to_string();
        }
        j.current_step = 2;
        if let Some(s) = j.steps.get_mut(1) {
            s.status = "running".to_string();
            s.detail = "Copiando archivos locales seleccionados...".to_string();
        }
    });

    // Paso 2: copiar contenido seleccionado al staging
    let launcher_src = resolve_launcher_source(req.launcher_path.as_deref())?;
    let launcher_name = launcher_src
        .file_name()
        .context("Nombre de archivo inválido para launcher")?;
    let launcher_stage = staging_dir.join(launcher_name);
    fs::copy(&launcher_src, &launcher_stage).with_context(|| {
        format!(
            "No se pudo copiar launcher desde `{}`",
            launcher_src.display()
        )
    })?;

    let docs_count = copy_selected_entries(&req.docs_paths, &staging_dir.join("docs"), "docs")?;
    let maps_count = copy_selected_entries(&req.maps_paths, &staging_dir.join("maps"), "maps")?;
    let zim_count = copy_selected_entries(&req.zim_paths, &staging_dir.join("zim"), "zim")?;

    let mut manifest_extras = String::new();

    if let Some(ref raw_model) = req.model_path {
        let trimmed = raw_model.trim();
        if !trimmed.is_empty() {
            let model_src = Path::new(trimmed);
            if !model_src.is_file() {
                bail!("El archivo de modelo `.gguf` no existe: `{trimmed}`");
            }
            let model_name = model_src
                .file_name()
                .and_then(|n| n.to_str())
                .context("Nombre de archivo `.gguf` inválido")?;
            let model_stage = staging_dir.join("models").join(model_name);
            fs::copy(model_src, &model_stage).with_context(|| {
                format!("No se pudo copiar el modelo `{}`", model_src.display())
            })?;
            manifest_extras.push_str(&format!(
                "\n[[models]]\nfilename = \"{}\"\nsource = \"models/{}\"\n",
                escape_toml_basic(model_name),
                escape_toml_basic(model_name)
            ));
            update_job(job_arc, on_update, |j| {
                j.logs.push(format!("Modelo agregado: {model_name}"));
            });
        }
    }

    if let Some(ref raw_engine) = req.engine_path {
        let trimmed = raw_engine.trim();
        if !trimmed.is_empty() {
            let engine_src = Path::new(trimmed);
            if !engine_src.is_file() {
                bail!("El binario de motor no existe: `{trimmed}`");
            }
            let engine_name = engine_src
                .file_name()
                .and_then(|n| n.to_str())
                .context("Nombre de binario de motor inválido")?;
            let backend = req
                .engine_backend
                .as_deref()
                .map(str::trim)
                .filter(|b| !b.is_empty())
                .unwrap_or("cpu-avx2");
            let engine_dir = staging_dir.join("engines").join(backend);
            fs::create_dir_all(&engine_dir)?;
            fs::copy(engine_src, engine_dir.join(engine_name)).with_context(|| {
                format!("No se pudo copiar el motor `{}`", engine_src.display())
            })?;
            manifest_extras.push_str(&format!(
                "\n[[engines]]\nbackend = \"{}\"\nsource = \"engines/{}/{}\"\n",
                escape_toml_basic(backend),
                escape_toml_basic(backend),
                escape_toml_basic(engine_name)
            ));
            update_job(job_arc, on_update, |j| {
                j.logs
                    .push(format!("Motor agregado: {engine_name} ({backend})"));
            });
        }
    }

    let catalog_line = if staging_dir.join("models").join("catalog.toml").is_file() {
        "catalog_path = \"models/catalog.toml\"\n"
    } else {
        ""
    };

    let manifest_toml = format!(
        "launcher_bin = \"{}\"\n\
biblioteca_dir = \"docs\"\n\
{catalog_line}\
maps_dir = \"maps\"\n\
zim_dir = \"zim\"\n\
{manifest_extras}",
        escape_toml_basic(&launcher_name.to_string_lossy())
    );
    let manifest_path = staging_dir.join("manifest.toml");
    fs::write(&manifest_path, manifest_toml.as_bytes())?;

    update_job(job_arc, on_update, |j| {
        j.logs.push(format!(
            "Contenido preparado -> docs={docs_count}, maps={maps_count}, zim={zim_count}"
        ));
        if let Some(s) = j.steps.get_mut(1) {
            s.status = "done".to_string();
            s.detail = format!("{docs_count} docs · {maps_count} mapas · {zim_count} zim");
        }
        j.current_step = 3;
        if let Some(s) = j.steps.get_mut(2) {
            s.status = "running".to_string();
            s.detail = "Construyendo USB, índice SQLite y CHECKSUMS.sha256...".to_string();
        }
    });

    // Paso 3: pack
    let out_dir = PathBuf::from(req.dest_dir.trim());
    fs::create_dir_all(&out_dir).with_context(|| {
        format!(
            "No se pudo crear el directorio destino `{}`",
            out_dir.display()
        )
    })?;
    let pack_report = run_pack(&manifest_path, &out_dir)?;

    update_job(job_arc, on_update, |j| {
        j.logs.push(format!(
            "pack OK -> {} documento(s) indexados, {} archivo(s) con SHA-256",
            pack_report.ingest_report.ingested, pack_report.checksummed_files
        ));
        j.indexed_docs = Some(pack_report.ingest_report.ingested);
        j.checksums_path = Some(pack_report.checksums_path.display().to_string());
        if let Some(s) = j.steps.get_mut(2) {
            s.status = "done".to_string();
            s.detail = format!(
                "{} docs indexados · {} archivos firmados",
                pack_report.ingest_report.ingested, pack_report.checksummed_files
            );
        }
        j.current_step = 4;
        if let Some(s) = j.steps.get_mut(3) {
            s.status = "running".to_string();
            s.detail = "Verificando SHA-256 y base SQLite FTS5...".to_string();
        }
    });

    // Paso 4: verify
    let verify_report = run_verify(&out_dir)?;
    update_job(job_arc, on_update, |j| {
        j.logs.push(format!(
            "verify OK -> {} archivo(s) SHA-256 íntegros | SQLite OK",
            verify_report.verified_files
        ));
        j.verified_files = Some(verify_report.verified_files);
        if let Some(s) = j.steps.get_mut(3) {
            s.status = "done".to_string();
            s.detail = format!("{} archivos verificados OK", verify_report.verified_files);
        }
        j.state = "done".to_string();
    });

    Ok(())
}

fn resolve_launcher_source(explicit: Option<&str>) -> Result<PathBuf> {
    if let Some(raw) = explicit.map(str::trim).filter(|s| !s.is_empty()) {
        let p = PathBuf::from(raw);
        if !p.is_file() {
            bail!("El binario `launcher` indicado no existe: `{raw}`");
        }
        return Ok(p);
    }

    if let Some(sibling) = find_sibling_launcher() {
        return Ok(PathBuf::from(sibling));
    }

    bail!(
        "No se encontró `launcher` junto a `usb-builder`. Indicá su ruta en el paso 2 (Contenido)."
    )
}

fn copy_selected_entries(paths: &[String], dest_dir: &Path, label: &str) -> Result<usize> {
    fs::create_dir_all(dest_dir)?;
    let mut count = 0usize;

    for raw in paths {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let src = Path::new(trimmed);
        if !src.exists() {
            bail!("Ruta no encontrada en `{label}`: `{trimmed}`");
        }
        if src.is_file() {
            let name = src
                .file_name()
                .context("Nombre de archivo inválido en la selección")?;
            fs::copy(src, dest_dir.join(name))
                .with_context(|| format!("Error al copiar `{}`", src.display()))?;
            count += 1;
        } else if src.is_dir() {
            count += copy_dir_count(src, dest_dir)?;
        }
    }

    Ok(count)
}

fn copy_dir_count(src_dir: &Path, dst_dir: &Path) -> Result<usize> {
    fs::create_dir_all(dst_dir)?;
    let mut copied = 0usize;
    let mut entries: Vec<_> = fs::read_dir(src_dir)?.collect::<std::result::Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let sp = entry.path();
        let dp = dst_dir.join(entry.file_name());
        let ft = entry.file_type()?;
        if ft.is_dir() {
            copied += copy_dir_count(&sp, &dp)?;
        } else if ft.is_file() {
            fs::copy(&sp, &dp).with_context(|| {
                format!(
                    "Error al copiar `{}` hacia `{}`",
                    sp.display(),
                    dp.display()
                )
            })?;
            copied += 1;
        }
    }
    Ok(copied)
}

fn escape_toml_basic(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

struct TempStagingGuard {
    path: PathBuf,
}

impl Drop for TempStagingGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
