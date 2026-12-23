//! Descubrimiento en solo lectura y servidor HTTP `Range` (`206 Partial Content`) para mapas `.pmtiles`.

use std::fs;
use std::io::SeekFrom;
use std::path::{Component, Path, PathBuf};

use axum::Json;
use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use futures_util::stream;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

/// Tamaño de bloque de lectura secuencial/parcial (`64 KiB`) para no cargar archivos `.pmtiles` en RAM.
const STREAM_CHUNK_BYTES: usize = 64 * 1024;

/// Metadatos básicos de un archivo `.pmtiles` descubierto en `<base_dir>/maps/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapFileInfo {
    pub filename: String,
    pub size_bytes: u64,
}

/// Respuesta JSON de `GET /api/maps`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapsListResponse {
    /// Indica que el subsistema HTTP `Range` de mapas offline está habilitado en `launcher`.
    pub enabled: bool,
    /// `true` cuando existe al menos un archivo `.pmtiles` válido en `maps/`.
    pub available: bool,
    pub maps_dir: String,
    pub maps: Vec<MapFileInfo>,
}

/// Resultado de evaluar la cabecera HTTP `Range: bytes=...` sobre un archivo de tamaño conocido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteRangeOutcome {
    Full,
    Partial { start: u64, end: u64 },
    Unsatisfiable,
}

/// Verifica sintácticamente que el nombre corresponda a un archivo `.pmtiles` simple sin *path traversal*.
pub fn is_safe_pmtiles_filename(filename: &str) -> bool {
    let trimmed = filename.trim();
    if trimmed.is_empty() || trimmed != filename {
        return false;
    }

    if filename == "."
        || filename == ".."
        || filename.contains("..")
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains(':')
        || filename.chars().any(char::is_control)
    {
        return false;
    }

    let mut comps = Path::new(filename).components();
    if !matches!(
        (comps.next(), comps.next()),
        (Some(Component::Normal(_)), None)
    ) {
        return false;
    }

    filename.len() > ".pmtiles".len() && filename.to_ascii_lowercase().ends_with(".pmtiles")
}

/// Escanea `<base_dir>/maps/` en modo solo lectura y devuelve los archivos `*.pmtiles` regulares
/// confinados dentro de `maps/`, ordenados alfabéticamente.
pub fn discover_pmtiles(maps_dir: &Path) -> Vec<MapFileInfo> {
    let Ok(canon_maps) = fs::canonicalize(maps_dir) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(&canon_maps) else {
        return Vec::new();
    };

    let mut discovered = Vec::new();
    for entry in entries.filter_map(std::result::Result::ok) {
        let raw_name = entry.file_name();
        let Some(name_str) = raw_name.to_str() else {
            continue;
        };
        if !is_safe_pmtiles_filename(name_str) {
            continue;
        }

        let Ok(canon_target) = fs::canonicalize(entry.path()) else {
            continue;
        };
        if !canon_target.starts_with(&canon_maps) || !canon_target.is_file() {
            continue;
        }

        let Ok(meta) = fs::metadata(&canon_target) else {
            continue;
        };
        discovered.push(MapFileInfo {
            filename: name_str.to_string(),
            size_bytes: meta.len(),
        });
    }

    discovered.sort_by(|a, b| a.filename.cmp(&b.filename));
    discovered
}

/// Construye el listado diagnóstico de `GET /api/maps`.
pub fn list_maps_response(maps_dir: &Path) -> MapsListResponse {
    let maps = discover_pmtiles(maps_dir);
    MapsListResponse {
        enabled: true,
        available: !maps.is_empty(),
        maps_dir: maps_dir.display().to_string(),
        maps,
    }
}

/// Resuelve y valida un archivo `.pmtiles` asegurando que no exista *path traversal* ni escape por symlink.
pub fn resolve_safe_pmtiles_path(
    maps_dir: &Path,
    raw_filename: &str,
) -> std::result::Result<PathBuf, (StatusCode, String)> {
    if !is_safe_pmtiles_filename(raw_filename) {
        return Err((
            StatusCode::BAD_REQUEST,
            format!(
                "Nombre de archivo `.pmtiles` inválido o rechazado por seguridad: `{raw_filename}`"
            ),
        ));
    }

    let Ok(canon_maps) = fs::canonicalize(maps_dir) else {
        return Err((
            StatusCode::NOT_FOUND,
            "El directorio local `maps/` no se encuentra disponible en el medio.".to_string(),
        ));
    };

    let candidate = maps_dir.join(raw_filename);
    let canon_target = match fs::canonicalize(&candidate) {
        Ok(p) => p,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Err((
                StatusCode::NOT_FOUND,
                format!("Archivo de mapa no encontrado: `{raw_filename}`."),
            ));
        }
        Err(_) => {
            return Err((
                StatusCode::NOT_FOUND,
                format!("No se pudo acceder al archivo de mapa: `{raw_filename}`."),
            ));
        }
    };

    if !canon_target.starts_with(&canon_maps) {
        return Err((
            StatusCode::FORBIDDEN,
            "Acceso denegado: el archivo apunta fuera del directorio `maps/`.".to_string(),
        ));
    }

    if !canon_target.is_file() {
        return Err((
            StatusCode::NOT_FOUND,
            "La ruta solicitada no corresponde a un archivo `.pmtiles` regular.".to_string(),
        ));
    }

    Ok(canon_target)
}

/// Evalúa una cabecera `Range` de rango simple (`bytes=start-end`, `bytes=start-` o `bytes=-suffix`)
/// conforme a RFC 9110 §14.1.2.
pub fn evaluate_range_header(raw_range: Option<&str>, file_size: u64) -> ByteRangeOutcome {
    let Some(raw) = raw_range else {
        return ByteRangeOutcome::Full;
    };

    let trimmed = raw.trim();
    let Some(prefix) = trimmed.get(..6) else {
        return ByteRangeOutcome::Unsatisfiable;
    };
    if !prefix.eq_ignore_ascii_case("bytes=") || file_size == 0 {
        return ByteRangeOutcome::Unsatisfiable;
    }

    let spec = trimmed[6..].trim();
    if spec.is_empty() || spec.contains(',') {
        return ByteRangeOutcome::Unsatisfiable;
    }

    let Some((left_raw, right_raw)) = spec.split_once('-') else {
        return ByteRangeOutcome::Unsatisfiable;
    };
    let left = left_raw.trim();
    let right = right_raw.trim();

    if left.is_empty() {
        // Rango sufijo: `bytes=-N`
        let Ok(suffix_len) = right.parse::<u64>() else {
            return ByteRangeOutcome::Unsatisfiable;
        };
        if suffix_len == 0 {
            return ByteRangeOutcome::Unsatisfiable;
        }
        let start = file_size.saturating_sub(suffix_len);
        return ByteRangeOutcome::Partial {
            start,
            end: file_size - 1,
        };
    }

    let Ok(start) = left.parse::<u64>() else {
        return ByteRangeOutcome::Unsatisfiable;
    };
    if start >= file_size {
        return ByteRangeOutcome::Unsatisfiable;
    }

    if right.is_empty() {
        // Rango abierto: `bytes=start-`
        return ByteRangeOutcome::Partial {
            start,
            end: file_size - 1,
        };
    }

    let Ok(end_requested) = right.parse::<u64>() else {
        return ByteRangeOutcome::Unsatisfiable;
    };
    if start > end_requested {
        return ByteRangeOutcome::Unsatisfiable;
    }

    ByteRangeOutcome::Partial {
        start,
        end: end_requested.min(file_size - 1),
    }
}

/// Sirve un archivo `.pmtiles` en solo lectura mediante streaming por bloques de `64 KiB`,
/// soportando `GET` y `HEAD`, `Accept-Ranges: bytes`, `206 Partial Content` y `416 Range Not Satisfiable`.
pub async fn serve_pmtiles_file(
    maps_dir: &Path,
    raw_filename: &str,
    req_headers: &HeaderMap,
    is_head: bool,
) -> Response {
    let resolved_path = match resolve_safe_pmtiles_path(maps_dir, raw_filename) {
        Ok(path) => path,
        Err((status, msg)) => {
            if is_head {
                return (status, Body::empty()).into_response();
            }
            return (status, Json(json!({ "error": msg }))).into_response();
        }
    };

    let mut file = match tokio::fs::File::open(&resolved_path).await {
        Ok(f) => f,
        Err(err) => {
            let status = if err.kind() == std::io::ErrorKind::NotFound {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            if is_head {
                return (status, Body::empty()).into_response();
            }
            return (
                status,
                Json(json!({
                    "error": format!("No se pudo abrir el archivo `.pmtiles` en modo solo lectura: {err}")
                })),
            )
                .into_response();
        }
    };

    let total_size = match file.metadata().await {
        Ok(meta) => meta.len(),
        Err(err) => {
            if is_head {
                return (StatusCode::INTERNAL_SERVER_ERROR, Body::empty()).into_response();
            }
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "error": format!("No se pudo leer el tamaño del archivo `.pmtiles`: {err}")
                })),
            )
                .into_response();
        }
    };

    let raw_range = match req_headers.get(header::RANGE) {
        None => None,
        Some(val) => match val.to_str() {
            Ok(s) => Some(s),
            Err(_) => return unsatisfiable_range_response(total_size),
        },
    };

    match evaluate_range_header(raw_range, total_size) {
        ByteRangeOutcome::Unsatisfiable => unsatisfiable_range_response(total_size),
        ByteRangeOutcome::Full => {
            let mut headers = base_pmtiles_headers(total_size);
            if is_head || total_size == 0 {
                return (StatusCode::OK, headers, Body::empty()).into_response();
            }
            let body = Body::from_stream(bounded_file_stream(file, total_size));
            // `headers` incluye `Accept-Ranges: bytes` y `Content-Length` exacto
            headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            (StatusCode::OK, headers, body).into_response()
        }
        ByteRangeOutcome::Partial { start, end } => {
            let content_len = end - start + 1;
            if !is_head && let Err(err) = file.seek(SeekFrom::Start(start)).await {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({
                        "error": format!("Error al posicionar lectura parcial en `.pmtiles`: {err}")
                    })),
                )
                    .into_response();
            }

            let mut headers = base_pmtiles_headers(content_len);
            headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            if let Ok(cr_val) = HeaderValue::from_str(&format!("bytes {start}-{end}/{total_size}"))
            {
                headers.insert(header::CONTENT_RANGE, cr_val);
            }

            if is_head {
                return (StatusCode::PARTIAL_CONTENT, headers, Body::empty()).into_response();
            }

            let body = Body::from_stream(bounded_file_stream(file, content_len));
            (StatusCode::PARTIAL_CONTENT, headers, body).into_response()
        }
    }
}

fn base_pmtiles_headers(content_length: u64) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/vnd.pmtiles"),
    );
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    if let Ok(len_val) = HeaderValue::from_str(&content_length.to_string()) {
        headers.insert(header::CONTENT_LENGTH, len_val);
    }
    headers
}

fn unsatisfiable_range_response(total_size: u64) -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::CONTENT_LENGTH, HeaderValue::from_static("0"));
    if let Ok(cr_val) = HeaderValue::from_str(&format!("bytes */{total_size}")) {
        headers.insert(header::CONTENT_RANGE, cr_val);
    }
    (StatusCode::RANGE_NOT_SATISFIABLE, headers, Body::empty()).into_response()
}

fn bounded_file_stream(
    file: tokio::fs::File,
    total_to_read: u64,
) -> impl futures_util::Stream<Item = std::result::Result<Bytes, std::io::Error>> + Send {
    stream::unfold((file, total_to_read), |(mut file, remaining)| async move {
        if remaining == 0 {
            return None;
        }

        let chunk_cap = (remaining.min(STREAM_CHUNK_BYTES as u64)) as usize;
        let mut buf = vec![0u8; chunk_cap];
        match file.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                let next_remaining = remaining.saturating_sub(n as u64);
                Some((Ok(Bytes::from(buf)), (file, next_remaining)))
            }
            Err(err) => Some((Err(err), (file, 0))),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_pmtiles_filenames_and_rejects_traversal() {
        assert!(is_safe_pmtiles_filename("world_overview.pmtiles"));
        assert!(is_safe_pmtiles_filename("ConoSur-2026.PMTILES"));

        for invalid in [
            "",
            ".pmtiles",
            " world.pmtiles",
            "../world.pmtiles",
            "..\\world.pmtiles",
            "sub/world.pmtiles",
            "C:world.pmtiles",
            "world.mbtiles",
            "world.pmtiles.txt",
        ] {
            assert!(
                !is_safe_pmtiles_filename(invalid),
                "debió rechazar {invalid}"
            );
        }
    }

    #[test]
    fn evaluates_rfc_9110_byte_ranges_accurately() {
        assert_eq!(evaluate_range_header(None, 1000), ByteRangeOutcome::Full);
        assert_eq!(
            evaluate_range_header(Some("bytes=0-126"), 1000),
            ByteRangeOutcome::Partial { start: 0, end: 126 }
        );
        assert_eq!(
            evaluate_range_header(Some("bytes=500-"), 1000),
            ByteRangeOutcome::Partial {
                start: 500,
                end: 999
            }
        );
        assert_eq!(
            evaluate_range_header(Some("bytes=-64"), 1000),
            ByteRangeOutcome::Partial {
                start: 936,
                end: 999
            }
        );
        // Clamp de `end` cuando supera `file_size - 1`
        assert_eq!(
            evaluate_range_header(Some("bytes=900-5000"), 1000),
            ByteRangeOutcome::Partial {
                start: 900,
                end: 999
            }
        );

        // Casos inválidos -> 416
        for bad in [
            "items=0-10",
            "bytes=",
            "bytes=1000-1005",
            "bytes=50-20",
            "bytes=-0",
            "bytes=0-10,20-30",
            "bytes=abc-def",
        ] {
            assert_eq!(
                evaluate_range_header(Some(bad), 1000),
                ByteRangeOutcome::Unsatisfiable,
                "debió rechazar {bad}"
            );
        }
        assert_eq!(
            evaluate_range_header(Some("bytes=0-0"), 0),
            ByteRangeOutcome::Unsatisfiable
        );
    }
}
