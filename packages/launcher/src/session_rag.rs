//! Índice RAG efímero en memoria RAM (`:memory:`) para documentos cargados en la sesión activa.
//!
//! Garantías de diseño (`00-offline-strict.md` y `AGENTS.md`):
//! - 0 % escrituras en disco o en el medio USB: tanto SQLite (`Connection::open_in_memory`) como
//!   los bytes originales para previsualización viven exclusivamente en RAM y desaparecen al
//!   limpiar la sesión o cerrar `launcher`.
//! - Límites estrictos de tamaño por archivo (`25 MiB`) y presupuesto total en RAM (`100 MiB`)
//!   para prevenir agotamiento de memoria (OOM).

use std::collections::BTreeMap;

use axum::http::{HeaderMap, StatusCode, header};
use rag_engine::{KnowledgeBase, SearchResult, StoredDocumentInfo, is_supported_filename};
use serde::{Deserialize, Serialize};

/// Tamaño máximo permitido por archivo subido a la sesión en RAM (`25 MiB`).
pub const MAX_SESSION_FILE_BYTES: usize = 25 * 1024 * 1024;

/// Presupuesto máximo acumulado en RAM para documentos efímeros de la sesión (`100 MiB`).
pub const MAX_SESSION_TOTAL_BYTES: usize = 100 * 1024 * 1024;

/// Límite de cuerpo HTTP en el endpoint de subida (`26 MiB`) para devolver errores `413` limpios.
pub const SESSION_UPLOAD_BODY_LIMIT_BYTES: usize = 26 * 1024 * 1024;

const RRF_FUSION_K: f64 = 60.0;

/// Resumen público de un documento activo en la sesión efímera en RAM.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionDocSummary {
    pub filename: String,
    pub rel_path: String,
    pub size_bytes: usize,
    pub total_pages: u32,
    pub chunks_count: usize,
    pub sha256: String,
}

/// Estado listado por `GET /api/session/docs`, `POST /api/session/upload` y `DELETE /api/session/docs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionDocsStateResponse {
    pub documents: Vec<SessionDocSummary>,
    pub total_bytes: usize,
    pub max_file_bytes: usize,
    pub max_total_bytes: usize,
}

/// Cuerpo JSON alternativo aceptado por `POST /api/session/upload`.
#[derive(Debug, Clone, Deserialize)]
struct JsonSessionUpload {
    filename: String,
    content: String,
}

/// Almacén efímero en RAM que combina un [`KnowledgeBase`] `:memory:` y los bytes originales.
pub struct SessionRagStore {
    kb: KnowledgeBase,
    raw_files: BTreeMap<String, Vec<u8>>,
    doc_meta: BTreeMap<String, StoredDocumentInfo>,
    total_bytes: usize,
}

impl SessionRagStore {
    /// Inicializa un almacén efímero vacío respaldado por SQLite `:memory:`.
    pub fn new() -> anyhow::Result<Self> {
        let kb = KnowledgeBase::open_in_memory()?;
        Ok(Self {
            kb,
            raw_files: BTreeMap::new(),
            doc_meta: BTreeMap::new(),
            total_bytes: 0,
        })
    }

    pub fn document_count(&self) -> usize {
        self.doc_meta.len()
    }

    pub fn is_empty(&self) -> bool {
        self.doc_meta.is_empty()
    }

    pub fn knowledge_base(&self) -> &KnowledgeBase {
        &self.kb
    }

    pub fn snapshot(&self) -> SessionDocsStateResponse {
        let documents = self
            .doc_meta
            .values()
            .map(|info| {
                let size_bytes = self
                    .raw_files
                    .get(&info.filename)
                    .map_or(0, std::vec::Vec::len);
                SessionDocSummary {
                    filename: info.filename.clone(),
                    rel_path: info.rel_path.clone(),
                    size_bytes,
                    total_pages: info.total_pages,
                    chunks_count: info.chunks_count,
                    sha256: info.sha256.clone(),
                }
            })
            .collect();

        SessionDocsStateResponse {
            documents,
            total_bytes: self.total_bytes,
            max_file_bytes: MAX_SESSION_FILE_BYTES,
            max_total_bytes: MAX_SESSION_TOTAL_BYTES,
        }
    }

    /// Obtiene una copia de los bytes crudos de un documento en sesión para visualización inline.
    pub fn get_raw_file(&self, filename: &str) -> Option<Vec<u8>> {
        self.raw_files.get(filename).cloned()
    }

    /// Valida e indexa un archivo (`.pdf`, `.txt`, `.md`) íntegramente en memoria RAM.
    pub fn ingest_uploaded_file(
        &mut self,
        raw_filename: &str,
        bytes: Vec<u8>,
    ) -> Result<SessionDocSummary, (StatusCode, String)> {
        let filename = validate_session_filename(raw_filename)?;

        if bytes.is_empty() {
            return Err((
                StatusCode::BAD_REQUEST,
                format!("El archivo `{filename}` está vacío."),
            ));
        }

        if bytes.len() > MAX_SESSION_FILE_BYTES {
            return Err((
                StatusCode::PAYLOAD_TOO_LARGE,
                format!(
                    "El archivo `{filename}` supera el límite máximo de {} MiB por documento en RAM.",
                    MAX_SESSION_FILE_BYTES / (1024 * 1024)
                ),
            ));
        }

        let previous_len = self.raw_files.get(&filename).map_or(0, std::vec::Vec::len);
        let projected_total = self
            .total_bytes
            .saturating_sub(previous_len)
            .saturating_add(bytes.len());

        if projected_total > MAX_SESSION_TOTAL_BYTES {
            return Err((
                StatusCode::PAYLOAD_TOO_LARGE,
                format!(
                    "Presupuesto de RAM de sesión excedido (máximo {} MiB acumulados). Limpiá los documentos de sesión antes de cargar más.",
                    MAX_SESSION_TOTAL_BYTES / (1024 * 1024)
                ),
            ));
        }

        let rel_path = format!("session/{filename}");
        let stored = self
            .kb
            .ingest_bytes(&filename, &rel_path, &bytes)
            .map_err(|err| {
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    format!("No se pudo extraer o indexar `{filename}` en memoria: {err}"),
                )
            })?;

        let size_bytes = bytes.len();
        self.raw_files.insert(filename.clone(), bytes);
        self.doc_meta.insert(filename.clone(), stored.clone());
        self.total_bytes = projected_total;

        Ok(SessionDocSummary {
            filename: stored.filename,
            rel_path: stored.rel_path,
            size_bytes,
            total_pages: stored.total_pages,
            chunks_count: stored.chunks_count,
            sha256: stored.sha256,
        })
    }

    /// Libera inmediatamente todos los documentos, vectores e índices `:memory:` de la sesión.
    pub fn clear(&mut self) -> Result<usize, String> {
        let removed_count = self.doc_meta.len();
        match KnowledgeBase::open_in_memory() {
            Ok(fresh_kb) => {
                self.kb = fresh_kb;
            }
            Err(_) => {
                self.kb
                    .clear_all()
                    .map_err(|e| format!("Error al vaciar índice de sesión en RAM: {e}"))?;
            }
        }
        self.raw_files.clear();
        self.doc_meta.clear();
        self.total_bytes = 0;
        Ok(removed_count)
    }

    /// Ejecuta búsqueda híbrida (`hybrid == true`) o FTS5 (`hybrid == false`) sobre los documentos
    /// efímeros en RAM, marcando cada cita con el prefijo explícito `[Sesión]`.
    pub fn search(
        &self,
        query: &str,
        limit: usize,
        hybrid: bool,
    ) -> anyhow::Result<Vec<SearchResult>> {
        if self.doc_meta.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }

        let mut hits = if hybrid {
            self.kb.search_hybrid(query, limit)?
        } else {
            self.kb.search_fts(query, limit)?
        };

        for hit in &mut hits {
            hit.citation = format_session_citation(&hit.filename, hit.page_number);
            hit.rel_path = format!("session/{}", hit.filename);
        }

        Ok(hits)
    }
}

/// Formatea la cita obligatoria marcando explícitamente que proviene de `[Sesión]`.
pub fn format_session_citation(filename: &str, page_number: u32) -> String {
    format!("[Sesión] [{filename} - pág. {page_number}]")
}

/// Valida que el nombre de archivo de sesión sea un nombre simple seguro y con extensión `.pdf`, `.txt` o `.md`.
pub fn validate_session_filename(raw: &str) -> Result<String, (StatusCode, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Falta el nombre de archivo del documento de sesión.".to_string(),
        ));
    }

    if trimmed == "."
        || trimmed == ".."
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.chars().any(char::is_control)
    {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("Nombre de archivo rechazado por seguridad: `{trimmed}`"),
        ));
    }

    if !is_supported_filename(trimmed) {
        return Err((
            StatusCode::BAD_REQUEST,
            format!(
                "Extensión no soportada en `{trimmed}`: solo se aceptan archivos `.pdf`, `.txt` y `.md`."
            ),
        ));
    }

    Ok(trimmed.to_string())
}

/// Extrae `(filename, raw_bytes)` soportando subida binaria directa (`?filename=` o `X-Filename`),
/// `multipart/form-data` y `application/json` (`{ filename, content }`).
pub fn extract_session_upload_payload(
    headers: &HeaderMap,
    query_filename: Option<&str>,
    body: &[u8],
) -> Result<(String, Vec<u8>), (StatusCode, String)> {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .trim();
    let ct_lower = content_type.to_ascii_lowercase();

    if ct_lower.starts_with("multipart/form-data") {
        return parse_multipart_single_file(content_type, body);
    }

    if ct_lower.starts_with("application/json") {
        let parsed: JsonSessionUpload = serde_json::from_slice(body).map_err(|err| {
            (
                StatusCode::BAD_REQUEST,
                format!("JSON de carga de sesión inválido: {err}"),
            )
        })?;
        return Ok((parsed.filename, parsed.content.into_bytes()));
    }

    let header_filename = headers.get("x-filename").and_then(|v| v.to_str().ok());
    let chosen_name = query_filename
        .filter(|s| !s.trim().is_empty())
        .or(header_filename)
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                "Indicá el nombre del archivo mediante `?filename=<archivo.pdf|md|txt>`, cabecera `X-Filename` o `multipart/form-data`.".to_string(),
            )
        })?;

    Ok((chosen_name.to_string(), body.to_vec()))
}

fn parse_multipart_single_file(
    content_type: &str,
    body: &[u8],
) -> Result<(String, Vec<u8>), (StatusCode, String)> {
    let boundary = extract_multipart_boundary(content_type).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            "Falta parámetro `boundary` en `multipart/form-data`.".to_string(),
        )
    })?;

    let delimiter = format!("--{boundary}");
    let delim_bytes = delimiter.as_bytes();

    let Some(first_pos) = find_subslice(body, delim_bytes) else {
        return Err((
            StatusCode::BAD_REQUEST,
            "Cuerpo `multipart/form-data` malformado: delimitador inicial no encontrado."
                .to_string(),
        ));
    };

    let mut cursor = first_pos + delim_bytes.len();
    while cursor < body.len() {
        if body[cursor..].starts_with(b"--") {
            break;
        }
        if body[cursor..].starts_with(b"\r\n") {
            cursor += 2;
        } else if body[cursor..].starts_with(b"\n") {
            cursor += 1;
        }

        let part_slice = &body[cursor..];
        let (headers_end, sep_len) = find_subslice(part_slice, b"\r\n\r\n")
            .map(|p| (p, 4))
            .or_else(|| find_subslice(part_slice, b"\n\n").map(|p| (p, 2)))
            .ok_or_else(|| {
                (
                    StatusCode::BAD_REQUEST,
                    "Cabeceras incompletas en parte `multipart/form-data`.".to_string(),
                )
            })?;

        let raw_headers = String::from_utf8_lossy(&part_slice[..headers_end]);
        let content_start = headers_end + sep_len;
        let rest = &part_slice[content_start..];

        let next_delim_rel = find_subslice(rest, delim_bytes).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                "Delimitador de cierre no encontrado en `multipart/form-data`.".to_string(),
            )
        })?;

        let mut data_end = next_delim_rel;
        if data_end >= 2 && &rest[data_end - 2..data_end] == b"\r\n" {
            data_end -= 2;
        } else if data_end >= 1 && rest[data_end - 1] == b'\n' {
            data_end -= 1;
        }

        if let Some(filename) = extract_filename_from_part_headers(&raw_headers) {
            return Ok((filename, rest[..data_end].to_vec()));
        }

        cursor += content_start + next_delim_rel + delim_bytes.len();
    }

    Err((
        StatusCode::BAD_REQUEST,
        "No se encontró ningún archivo con `filename` dentro del cuerpo `multipart/form-data`."
            .to_string(),
    ))
}

fn extract_multipart_boundary(content_type: &str) -> Option<String> {
    for part in content_type.split(';').skip(1) {
        let trimmed = part.trim();
        if let Some((k, v)) = trimmed.split_once('=')
            && k.trim().eq_ignore_ascii_case("boundary")
        {
            let clean = v.trim().trim_matches('"');
            if !clean.is_empty() {
                return Some(clean.to_string());
            }
        }
    }
    None
}

fn extract_filename_from_part_headers(raw_headers: &str) -> Option<String> {
    for line in raw_headers.lines() {
        let Some((name, val)) = line.split_once(':') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case("content-disposition") {
            continue;
        }
        for attr in val.split(';') {
            let trimmed = attr.trim();
            if let Some((k, v)) = trimmed.split_once('=')
                && k.trim().eq_ignore_ascii_case("filename")
            {
                let unquoted = v.trim().trim_matches('"');
                // Extraer solo el nombre base en caso de clientes antiguos que envían ruta completa
                let basename = unquoted
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or(unquoted)
                    .trim();
                if !basename.is_empty() {
                    return Some(basename.to_string());
                }
            }
        }
    }
    None
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Combina los resultados permanentes del USB con los documentos efímeros `[Sesión]` en RAM.
///
/// - Si solo una fuente tiene resultados, conserva sus puntajes originales truncados a `limit`.
/// - Si ambas fuentes devuelven fragmentos, fusiona sus rankings mediante RRF normalizado
///   (con ligero desempate a favor de los documentos recién subidos a `[Sesión]`) para que
///   coexistan sin que diferencias de escala (ej. BM25 `v1` vs RRF `v2`) oculten una fuente.
pub fn fuse_usb_and_session_results(
    mut usb_hits: Vec<SearchResult>,
    mut session_hits: Vec<SearchResult>,
    limit: usize,
) -> Vec<SearchResult> {
    if limit == 0 {
        return Vec::new();
    }
    if session_hits.is_empty() {
        usb_hits.truncate(limit);
        return usb_hits;
    }
    if usb_hits.is_empty() {
        session_hits.truncate(limit);
        return session_hits;
    }

    let mut combined: Vec<(f64, SearchResult)> =
        Vec::with_capacity(usb_hits.len() + session_hits.len());

    for (idx, mut hit) in session_hits.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let rank = (idx + 1) as f64;
        // Ligero bono de prioridad para documentos cargados explícitamente en la sesión actual
        let fused_score = (1.0 / (RRF_FUSION_K + rank)) + 0.0005;
        hit.score = fused_score;
        combined.push((fused_score, hit));
    }

    for (idx, mut hit) in usb_hits.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let rank = (idx + 1) as f64;
        let fused_score = 1.0 / (RRF_FUSION_K + rank);
        hit.score = fused_score;
        combined.push((fused_score, hit));
    }

    combined.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.rel_path.cmp(&b.1.rel_path))
            .then_with(|| a.1.page_number.cmp(&b.1.page_number))
    });
    combined.truncate(limit);

    combined.into_iter().map(|(_, hit)| hit).collect()
}
