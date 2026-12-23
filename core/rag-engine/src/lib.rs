//! Motor de recuperación documental 100 % offline (`SQLite` + `FTS5`) con modo anti-alucinación.
//!
//! Cumple con `.agents/rules/00-offline-strict.md`:
//! - Opera sobre un único archivo `knowledge.sqlite` portable usando `rusqlite` (`bundled`).
//! - Soporta búsqueda léxica en español con o sin tildes (`unicode61 remove_diacritics 2`).
//! - Exige trazabilidad estricta con el formato `[Archivo.pdf - pág. X]`.

mod chunker;
mod embed;
mod extractor;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::chunker::{DEFAULT_CHUNK_CHARS, DEFAULT_OVERLAP_CHARS, split_into_chunks};
use crate::embed::{
    EMBEDDING_DIMS, cosine_similarity_le_blob, embed_text_256, encode_vector_f32_le,
};
use crate::extractor::{extract_document, is_supported_document, read_file_bytes};

/// Versión legada del esquema SQLite (`v1.0.0` — `v1.2.0`, FTS5 puro).
pub const SCHEMA_VERSION_V1: i32 = 1;

/// Versión activa del esquema SQLite (`PRAGMA user_version`) para `ark-ai` `v1.3.0+` (FTS5 + vectores locales).
pub const SCHEMA_VERSION: i32 = 2;

const RRF_K: f64 = 60.0;
const MIN_VECTOR_COSINE_SIM: f32 = 0.14;

const SCHEMA_SQL: &str = "
CREATE TABLE IF NOT EXISTS documents (
    id INTEGER PRIMARY KEY,
    filename TEXT NOT NULL,
    rel_path TEXT NOT NULL UNIQUE,
    sha256 TEXT NOT NULL,
    total_pages INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS chunks (
    id INTEGER PRIMARY KEY,
    doc_id INTEGER NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    page_number INTEGER NOT NULL,
    chunk_index INTEGER NOT NULL,
    content TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_chunks_doc_id ON chunks(doc_id);

CREATE VIRTUAL TABLE IF NOT EXISTS chunks_fts USING fts5(
    content,
    content='chunks',
    content_rowid='id',
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER IF NOT EXISTS chunks_ai AFTER INSERT ON chunks BEGIN
    INSERT INTO chunks_fts(rowid, content) VALUES (new.id, new.content);
END;

CREATE TRIGGER IF NOT EXISTS chunks_ad AFTER DELETE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, content) VALUES('delete', old.id, old.content);
END;

CREATE TRIGGER IF NOT EXISTS chunks_au AFTER UPDATE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, content) VALUES('delete', old.id, old.content);
    INSERT INTO chunks_fts(rowid, content) VALUES (new.id, new.content);
END;
";

const SCHEMA_V2_VECTORS_SQL: &str = "
CREATE TABLE IF NOT EXISTS chunk_vectors (
    chunk_id INTEGER PRIMARY KEY REFERENCES chunks(id) ON DELETE CASCADE,
    dims INTEGER NOT NULL,
    vector BLOB NOT NULL
);
";

/// Cita trazable a un documento local verificado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCitation {
    pub file_name: String,
    pub page: u32,
}

impl SourceCitation {
    /// Formatea la cita según la regla estricta `[Archivo.pdf - pág. X]`.
    pub fn format_strict(&self) -> String {
        format_citation(&self.file_name, self.page)
    }
}

/// Formatea una cita documental canónica `[Archivo.pdf - pág. X]`.
pub fn format_citation(filename: &str, page_number: u32) -> String {
    format!("[{filename} - pág. {page_number}]")
}

/// Resumen estadístico devuelto tras ejecutar [`KnowledgeBase::ingest_directory`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IngestReport {
    pub ingested: usize,
    pub updated: usize,
    pub skipped: usize,
    pub chunks_created: usize,
}

/// Metadatos de un documento indexado (en disco o en sesión efímera en RAM).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredDocumentInfo {
    pub filename: String,
    pub rel_path: String,
    pub sha256: String,
    pub total_pages: u32,
    pub chunks_count: usize,
}

/// Verifica si un nombre de archivo posee una extensión documental soportada (`.pdf`, `.md`, `.txt`).
pub fn is_supported_filename(filename: &str) -> bool {
    is_supported_document(Path::new(filename))
}

/// Fragmento recuperado mediante SQLite FTS5 con puntaje de relevancia y cita obligatoria.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    pub filename: String,
    pub rel_path: String,
    pub page_number: u32,
    pub content: String,
    pub score: f64,
    pub citation: String,
}

/// Base de conocimiento portable respaldada por SQLite + FTS5 + vectores locales (`bundled`).
pub struct KnowledgeBase {
    conn: Connection,
    schema_version: i32,
}

impl KnowledgeBase {
    /// Devuelve la versión de esquema (`PRAGMA user_version`) detectada al abrir la base (`1` o `2`).
    pub fn schema_version(&self) -> i32 {
        self.schema_version
    }

    /// Indica si la base dispone del esquema `v2` y vectores locales listos para búsqueda híbrida.
    pub fn hybrid_search_available(&self) -> bool {
        if self.schema_version < SCHEMA_VERSION {
            return false;
        }
        self.has_populated_vectors()
    }

    /// Abre o inicializa el archivo SQLite en `db_path`, migrando `v1 -> v2` si corresponde y activando claves foráneas.
    pub fn open(db_path: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).with_context(|| {
                format!(
                    "No se pudo crear el directorio para la base SQLite `{}`",
                    parent.display()
                )
            })?;
        }

        let conn = Connection::open(db_path).with_context(|| {
            format!(
                "No se pudo abrir la base de conocimiento `{}`",
                db_path.display()
            )
        })?;

        Self::init_connection(conn)
    }

    /// Abre una base de conocimiento existente en modo estricto de solo lectura
    /// (`SQLITE_OPEN_READ_ONLY`), ideal para unidades USB con protección física contra escritura.
    ///
    /// Retrocompatible con bases `user_version == 1` (opera en modo FTS5 puro sin exigir `chunk_vectors`)
    /// y bases `user_version == 2` (habilita búsqueda híbrida FTS5 + vectorial).
    pub fn open_read_only(db_path: &Path) -> Result<Self> {
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let conn = Connection::open_with_flags(db_path, flags).with_context(|| {
            format!(
                "No se pudo abrir en modo solo lectura la base `{}`",
                db_path.display()
            )
        })?;

        conn.pragma_update(None, "busy_timeout", 5_000)
            .context("No se pudo configurar PRAGMA busy_timeout en modo solo lectura")?;

        let current_version = read_user_version(&conn)?;
        if current_version != SCHEMA_VERSION_V1 && current_version != SCHEMA_VERSION {
            bail!(
                "Versión de esquema SQLite incompatible en `{}`: encontrada user_version={current_version}, soportadas {SCHEMA_VERSION_V1} o {SCHEMA_VERSION}",
                db_path.display()
            );
        }

        Ok(Self {
            conn,
            schema_version: current_version,
        })
    }

    /// Abre una base de conocimiento efímera en memoria RAM (ideal para pruebas y diagnósticos).
    pub fn open_in_memory() -> Result<Self> {
        let conn =
            Connection::open_in_memory().context("No se pudo inicializar SQLite en memoria")?;
        Self::init_connection(conn)
    }

    fn init_connection(mut conn: Connection) -> Result<Self> {
        let current_version = read_user_version(&conn)?;
        if current_version != 0
            && current_version != SCHEMA_VERSION_V1
            && current_version != SCHEMA_VERSION
        {
            bail!(
                "Versión de esquema SQLite incompatible: encontrada user_version={current_version}, soportadas {SCHEMA_VERSION_V1} o {SCHEMA_VERSION}"
            );
        }

        conn.pragma_update(None, "foreign_keys", "ON")
            .context("No se pudo activar PRAGMA foreign_keys = ON")?;
        conn.pragma_update(None, "busy_timeout", 5_000)
            .context("No se pudo configurar PRAGMA busy_timeout")?;
        conn.execute_batch(SCHEMA_SQL)
            .context("Error al inicializar el esquema SQLite FTS5 de knowledge.sqlite")?;
        conn.execute_batch(SCHEMA_V2_VECTORS_SQL)
            .context("Error al inicializar la tabla vectorial chunk_vectors (esquema v2)")?;

        if current_version == SCHEMA_VERSION_V1 {
            backfill_missing_chunk_vectors(&mut conn)
                .context("Error al migrar vectores locales durante actualización v1 -> v2")?;
        }

        if current_version != SCHEMA_VERSION {
            conn.pragma_update(None, "user_version", SCHEMA_VERSION)
                .context("No se pudo fijar PRAGMA user_version = 2 en knowledge.sqlite")?;
        }

        Ok(Self {
            conn,
            schema_version: SCHEMA_VERSION,
        })
    }

    /// Recorre recursivamente `dir` indexando archivos `.md`, `.txt` y `.pdf`.
    ///
    /// - Si `rel_path` y `sha256` coinciden con un registro previo, se omite (`skipped`).
    /// - Si el archivo cambió su hash SHA-256, se reemplazan de forma atómica el documento y sus chunks.
    pub fn ingest_directory(&mut self, dir: &Path) -> Result<IngestReport> {
        if !dir.is_dir() {
            bail!(
                "El directorio de ingesta `{}` no existe o no es un directorio válido",
                dir.display()
            );
        }

        let mut files = Vec::new();
        collect_supported_files(dir, &mut files)?;
        files.sort();

        let mut report = IngestReport::default();

        for file_path in files {
            let rel_path = portable_relative_path(dir, &file_path)?;
            let filename = file_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&rel_path)
                .to_string();

            let raw_bytes = read_file_bytes(&file_path)?;
            let sha256 = compute_sha256_hex(&raw_bytes);

            let existing: Option<(i64, String)> = self
                .conn
                .query_row(
                    "SELECT id, sha256 FROM documents WHERE rel_path = ?1",
                    params![&rel_path],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .with_context(|| {
                    format!("Error al verificar estado previo de `{rel_path}` en SQLite")
                })?;

            if let Some((_, ref existing_hash)) = existing
                && existing_hash == &sha256
            {
                report.skipped += 1;
                continue;
            }

            let extracted = extract_document(&file_path, &raw_bytes)?;

            let tx = self
                .conn
                .transaction()
                .context("No se pudo iniciar transacción SQLite para ingesta")?;

            if let Some((existing_id, _)) = existing {
                tx.execute("DELETE FROM documents WHERE id = ?1", params![existing_id])
                    .with_context(|| {
                        format!("No se pudo reemplazar el documento previo `{rel_path}`")
                    })?;
                report.updated += 1;
            } else {
                report.ingested += 1;
            }

            tx.execute(
                "INSERT INTO documents (filename, rel_path, sha256, total_pages) VALUES (?1, ?2, ?3, ?4)",
                params![&filename, &rel_path, &sha256, i64::from(extracted.total_pages)],
            )
            .with_context(|| format!("Error al registrar documento `{rel_path}`"))?;

            let doc_id = tx.last_insert_rowid();

            {
                let mut insert_chunk = tx.prepare_cached(
                    "INSERT INTO chunks (doc_id, page_number, chunk_index, content) VALUES (?1, ?2, ?3, ?4)",
                )?;
                let mut insert_vec = tx.prepare_cached(
                    "INSERT INTO chunk_vectors (chunk_id, dims, vector) VALUES (?1, ?2, ?3)",
                )?;
                let dims_i64 = i64::try_from(EMBEDDING_DIMS).unwrap_or(256);

                for (page_number, page_text) in &extracted.pages {
                    let page_chunks =
                        split_into_chunks(page_text, DEFAULT_CHUNK_CHARS, DEFAULT_OVERLAP_CHARS);

                    for (chunk_idx, chunk_content) in page_chunks.iter().enumerate() {
                        let chunk_idx_i64 = i64::try_from(chunk_idx).unwrap_or(i64::MAX);
                        insert_chunk.execute(params![
                            doc_id,
                            i64::from(*page_number),
                            chunk_idx_i64,
                            chunk_content
                        ])?;
                        let chunk_id = tx.last_insert_rowid();

                        if let Some(embedding) = embed_text_256(chunk_content) {
                            let blob = encode_vector_f32_le(&embedding);
                            insert_vec.execute(params![chunk_id, dims_i64, blob])?;
                        }

                        report.chunks_created += 1;
                    }
                }
            }

            tx.commit()
                .with_context(|| format!("Error al confirmar ingesta de `{rel_path}`"))?;
        }

        Ok(report)
    }

    /// Indexa un documento directamente desde bytes en memoria RAM (`.pdf`, `.md` o `.txt`),
    /// sin realizar ninguna escritura en disco ni tocar el medio USB.
    pub fn ingest_bytes(
        &mut self,
        filename: &str,
        rel_path: &str,
        raw_bytes: &[u8],
    ) -> Result<StoredDocumentInfo> {
        let virtual_path = Path::new(filename);
        if !is_supported_document(virtual_path) {
            bail!(
                "Formato no soportado para `{filename}`: solo se aceptan `.pdf`, `.txt` y `.md`."
            );
        }

        let sha256 = compute_sha256_hex(raw_bytes);
        let extracted = extract_document(virtual_path, raw_bytes)?;

        let existing: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM documents WHERE rel_path = ?1",
                params![rel_path],
                |row| row.get(0),
            )
            .optional()
            .with_context(|| format!("Error al consultar estado previo de `{rel_path}` en RAM"))?;

        let tx = self
            .conn
            .transaction()
            .context("No se pudo iniciar transacción SQLite en memoria")?;

        if let Some(existing_id) = existing {
            tx.execute("DELETE FROM documents WHERE id = ?1", params![existing_id])
                .with_context(|| {
                    format!("No se pudo reemplazar el documento previo `{rel_path}`")
                })?;
        }

        tx.execute(
            "INSERT INTO documents (filename, rel_path, sha256, total_pages) VALUES (?1, ?2, ?3, ?4)",
            params![filename, rel_path, &sha256, i64::from(extracted.total_pages)],
        )
        .with_context(|| format!("Error al registrar documento en memoria `{rel_path}`"))?;

        let doc_id = tx.last_insert_rowid();
        let mut chunks_created: usize = 0;

        {
            let mut insert_chunk = tx.prepare_cached(
                "INSERT INTO chunks (doc_id, page_number, chunk_index, content) VALUES (?1, ?2, ?3, ?4)",
            )?;
            let mut insert_vec = tx.prepare_cached(
                "INSERT INTO chunk_vectors (chunk_id, dims, vector) VALUES (?1, ?2, ?3)",
            )?;
            let dims_i64 = i64::try_from(EMBEDDING_DIMS).unwrap_or(256);

            for (page_number, page_text) in &extracted.pages {
                let page_chunks =
                    split_into_chunks(page_text, DEFAULT_CHUNK_CHARS, DEFAULT_OVERLAP_CHARS);

                for (chunk_idx, chunk_content) in page_chunks.iter().enumerate() {
                    let chunk_idx_i64 = i64::try_from(chunk_idx).unwrap_or(i64::MAX);
                    insert_chunk.execute(params![
                        doc_id,
                        i64::from(*page_number),
                        chunk_idx_i64,
                        chunk_content
                    ])?;
                    let chunk_id = tx.last_insert_rowid();

                    if let Some(embedding) = embed_text_256(chunk_content) {
                        let blob = encode_vector_f32_le(&embedding);
                        insert_vec.execute(params![chunk_id, dims_i64, blob])?;
                    }

                    chunks_created += 1;
                }
            }
        }

        tx.commit()
            .with_context(|| format!("Error al confirmar ingesta en memoria de `{rel_path}`"))?;

        Ok(StoredDocumentInfo {
            filename: filename.to_string(),
            rel_path: rel_path.to_string(),
            sha256,
            total_pages: extracted.total_pages,
            chunks_count: chunks_created,
        })
    }

    /// Devuelve la cantidad de documentos actualmente indexados en la instancia.
    pub fn document_count(&self) -> usize {
        let count_i64: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM documents", [], |row| row.get(0))
            .unwrap_or(0);
        usize::try_from(count_i64.max(0)).unwrap_or(0)
    }

    /// Lista todos los documentos actualmente indexados junto con su conteo de fragmentos.
    pub fn list_documents(&self) -> Result<Vec<StoredDocumentInfo>> {
        let mut stmt = self
            .conn
            .prepare_cached(
                "SELECT
                    d.filename,
                    d.rel_path,
                    d.sha256,
                    d.total_pages,
                    COUNT(c.id) AS chunks_count
                 FROM documents d
                 LEFT JOIN chunks c ON c.doc_id = d.id
                 GROUP BY d.id
                 ORDER BY d.id ASC",
            )
            .context("Error al listar documentos indexados")?;

        let rows = stmt.query_map([], |row| {
            let filename: String = row.get(0)?;
            let rel_path: String = row.get(1)?;
            let sha256: String = row.get(2)?;
            let pages_i64: i64 = row.get(3)?;
            let chunks_i64: i64 = row.get(4)?;
            Ok(StoredDocumentInfo {
                filename,
                rel_path,
                sha256,
                total_pages: u32::try_from(pages_i64.max(1)).unwrap_or(1),
                chunks_count: usize::try_from(chunks_i64.max(0)).unwrap_or(0),
            })
        })?;

        let mut docs = Vec::new();
        for item in rows {
            docs.push(item?);
        }
        Ok(docs)
    }

    /// Elimina todos los documentos, fragmentos, entradas FTS5 y vectores de la base en curso.
    pub fn clear_all(&mut self) -> Result<usize> {
        let deleted = self
            .conn
            .execute("DELETE FROM documents", [])
            .context("Error al vaciar documentos de la base SQLite")?;
        Ok(deleted)
    }

    /// Realiza una búsqueda léxica tolerante a tildes y caracteres especiales usando `FTS5` + `BM25`.
    pub fn search_fts(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let Some(sanitized_query) = sanitize_fts5_query(query) else {
            return Ok(Vec::new());
        };

        let limit_i64 = i64::try_from(limit).unwrap_or(i64::MAX);

        let mut stmt = self
            .conn
            .prepare_cached(
                "SELECT
                    d.filename,
                    d.rel_path,
                    c.page_number,
                    c.content,
                    bm25(chunks_fts) AS raw_rank
                 FROM chunks_fts
                 JOIN chunks c ON c.id = chunks_fts.rowid
                 JOIN documents d ON d.id = c.doc_id
                 WHERE chunks_fts MATCH ?1
                 ORDER BY raw_rank ASC, d.rel_path ASC, c.page_number ASC, c.chunk_index ASC
                 LIMIT ?2",
            )
            .context("Error al preparar consulta FTS5")?;

        let rows = stmt
            .query_map(params![sanitized_query, limit_i64], |row| {
                let filename: String = row.get(0)?;
                let rel_path: String = row.get(1)?;
                let page_i64: i64 = row.get(2)?;
                let content: String = row.get(3)?;
                let raw_rank: f64 = row.get(4)?;

                let page_number = u32::try_from(page_i64.max(1)).unwrap_or(1);
                // En SQLite FTS5, bm25() devuelve valores negativos donde más negativo = mayor relevancia.
                let score = (-raw_rank).max(0.0);
                let citation = format_citation(&filename, page_number);

                Ok(SearchResult {
                    filename,
                    rel_path,
                    page_number,
                    content,
                    score,
                    citation,
                })
            })
            .context("Error al ejecutar búsqueda sobre chunks_fts")?;

        let mut results = Vec::new();
        for item in rows {
            results.push(item?);
        }

        Ok(results)
    }

    /// Alias ergonómico de [`KnowledgeBase::search_fts`] (búsqueda léxica FTS5 pura).
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        self.search_fts(query, limit)
    }

    /// Ejecuta búsqueda híbrida combinando ranking léxico (`FTS5 BM25`) y similitud coseno
    /// sobre `chunk_vectors` (`256` dims `f32` little-endian) mediante **Reciprocal Rank Fusion**
    /// (`1.0 / (60.0 + rank)`).
    ///
    /// Si la base tiene esquema `v1` o `chunk_vectors` está vacía, hace fallback transparente
    /// a [`KnowledgeBase::search_fts`].
    pub fn search_hybrid(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        if self.schema_version < SCHEMA_VERSION || !self.has_populated_vectors() {
            return self.search_fts(query, limit);
        }

        let Some(query_vec) = embed_text_256(query) else {
            return Ok(Vec::new());
        };

        let candidate_pool = limit.saturating_mul(4).clamp(24, 120);
        let fts_candidates = self.query_fts_ranked_ids(query, candidate_pool)?;
        let vec_candidates = self.query_vector_ranked_ids(&query_vec, candidate_pool)?;

        if fts_candidates.is_empty() && vec_candidates.is_empty() {
            return Ok(Vec::new());
        }

        // Acumulación Reciprocal Rank Fusion: score(d) = sum(1.0 / (60.0 + rank_i))
        let mut rrf_scores: BTreeMap<i64, f64> = BTreeMap::new();
        let mut cached_results: BTreeMap<i64, SearchResult> = BTreeMap::new();

        for (idx, (chunk_id, fts_res)) in fts_candidates.into_iter().enumerate() {
            let rank = (idx + 1) as f64;
            *rrf_scores.entry(chunk_id).or_insert(0.0) += 1.0 / (RRF_K + rank);
            cached_results.insert(chunk_id, fts_res);
        }

        for (idx, chunk_id) in vec_candidates.into_iter().enumerate() {
            let rank = (idx + 1) as f64;
            *rrf_scores.entry(chunk_id).or_insert(0.0) += 1.0 / (RRF_K + rank);
        }

        let mut fused: Vec<(i64, f64)> = rrf_scores.into_iter().collect();
        fused.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        fused.truncate(limit);

        let mut output = Vec::with_capacity(fused.len());
        for (chunk_id, rrf_score) in fused {
            if let Some(mut item) = cached_results.remove(&chunk_id) {
                item.score = rrf_score;
                output.push(item);
            } else if let Some(item) = self.fetch_chunk_by_id(chunk_id, rrf_score)? {
                output.push(item);
            }
        }

        Ok(output)
    }

    fn has_populated_vectors(&self) -> bool {
        let table_exists: bool = self
            .conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'chunk_vectors')",
                [],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if !table_exists {
            return false;
        }

        self.conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM chunk_vectors LIMIT 1)",
                [],
                |row| row.get(0),
            )
            .unwrap_or(false)
    }

    fn query_fts_ranked_ids(
        &self,
        raw_query: &str,
        limit: usize,
    ) -> Result<Vec<(i64, SearchResult)>> {
        let Some(sanitized_query) = sanitize_fts5_query(raw_query) else {
            return Ok(Vec::new());
        };
        let limit_i64 = i64::try_from(limit).unwrap_or(i64::MAX);

        let mut stmt = self
            .conn
            .prepare_cached(
                "SELECT
                    c.id,
                    d.filename,
                    d.rel_path,
                    c.page_number,
                    c.content,
                    bm25(chunks_fts) AS raw_rank
                 FROM chunks_fts
                 JOIN chunks c ON c.id = chunks_fts.rowid
                 JOIN documents d ON d.id = c.doc_id
                 WHERE chunks_fts MATCH ?1
                 ORDER BY raw_rank ASC, d.rel_path ASC, c.page_number ASC, c.chunk_index ASC
                 LIMIT ?2",
            )
            .context("Error al preparar consulta FTS5 para búsqueda híbrida")?;

        let rows = stmt.query_map(params![sanitized_query, limit_i64], |row| {
            let chunk_id: i64 = row.get(0)?;
            let filename: String = row.get(1)?;
            let rel_path: String = row.get(2)?;
            let page_i64: i64 = row.get(3)?;
            let content: String = row.get(4)?;
            let raw_rank: f64 = row.get(5)?;

            let page_number = u32::try_from(page_i64.max(1)).unwrap_or(1);
            let score = (-raw_rank).max(0.0);
            let citation = format_citation(&filename, page_number);

            Ok((
                chunk_id,
                SearchResult {
                    filename,
                    rel_path,
                    page_number,
                    content,
                    score,
                    citation,
                },
            ))
        })?;

        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    fn query_vector_ranked_ids(
        &self,
        query_vec: &[f32; EMBEDDING_DIMS],
        limit: usize,
    ) -> Result<Vec<i64>> {
        let dims_expected = i64::try_from(EMBEDDING_DIMS).unwrap_or(256);
        let mut stmt = self
            .conn
            .prepare_cached("SELECT chunk_id, dims, vector FROM chunk_vectors")
            .context("Error al preparar escaneo vectorial sobre chunk_vectors")?;

        let rows = stmt.query_map([], |row| {
            let chunk_id: i64 = row.get(0)?;
            let dims: i64 = row.get(1)?;
            let blob_ref = row.get_ref(2)?;
            let sim_opt = if dims == dims_expected {
                blob_ref
                    .as_blob()
                    .ok()
                    .and_then(|bytes| cosine_similarity_le_blob(query_vec, bytes))
            } else {
                None
            };
            Ok((chunk_id, sim_opt))
        })?;

        let mut scored: Vec<(i64, f32)> = Vec::new();
        for item in rows {
            let (chunk_id, sim_opt) = item?;
            if let Some(sim) = sim_opt
                && sim >= MIN_VECTOR_COSINE_SIM
            {
                scored.push((chunk_id, sim));
            }
        }

        scored.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        scored.truncate(limit);

        Ok(scored.into_iter().map(|(id, _)| id).collect())
    }

    fn fetch_chunk_by_id(&self, chunk_id: i64, score: f64) -> Result<Option<SearchResult>> {
        self.conn
            .query_row(
                "SELECT d.filename, d.rel_path, c.page_number, c.content
                 FROM chunks c
                 JOIN documents d ON d.id = c.doc_id
                 WHERE c.id = ?1",
                params![chunk_id],
                |row| {
                    let filename: String = row.get(0)?;
                    let rel_path: String = row.get(1)?;
                    let page_i64: i64 = row.get(2)?;
                    let content: String = row.get(3)?;
                    let page_number = u32::try_from(page_i64.max(1)).unwrap_or(1);
                    let citation = format_citation(&filename, page_number);

                    Ok(SearchResult {
                        filename,
                        rel_path,
                        page_number,
                        content,
                        score,
                        citation,
                    })
                },
            )
            .optional()
            .with_context(|| format!("Error al recuperar chunk id={chunk_id}"))
    }
}

fn backfill_missing_chunk_vectors(conn: &mut Connection) -> Result<()> {
    let missing: Vec<(i64, String)> = {
        let mut stmt = conn.prepare(
            "SELECT c.id, c.content
             FROM chunks c
             LEFT JOIN chunk_vectors cv ON cv.chunk_id = c.id
             WHERE cv.chunk_id IS NULL",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let mut collected = Vec::new();
        for item in rows {
            collected.push(item?);
        }
        collected
    };

    if missing.is_empty() {
        return Ok(());
    }

    let tx = conn.transaction()?;
    {
        let mut insert_vec = tx.prepare_cached(
            "INSERT INTO chunk_vectors (chunk_id, dims, vector) VALUES (?1, ?2, ?3)",
        )?;
        let dims_i64 = i64::try_from(EMBEDDING_DIMS).unwrap_or(256);

        for (chunk_id, content) in &missing {
            if let Some(vec) = embed_text_256(content) {
                let blob = encode_vector_f32_le(&vec);
                insert_vec.execute(params![chunk_id, dims_i64, blob])?;
            }
        }
    }
    tx.commit()?;
    Ok(())
}

/// Sanitiza una consulta libre de usuario para volverla segura frente a la gramática `MATCH` de FTS5.
///
/// Extrae tokens alfanuméricos Unicode, descarta operadores peligrosos (`-`, `"`, `*`, `:`, paréntesis)
/// y entrecomilla cada término para evitar colisiones con palabras reservadas (`AND`, `OR`, `NOT`, `NEAR`).
pub fn sanitize_fts5_query(raw_query: &str) -> Option<String> {
    let tokens: Vec<String> = raw_query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|tok| !tok.is_empty())
        .map(|tok| format!("\"{tok}\""))
        .collect();

    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" OR "))
    }
}

/// Construye el bloque de contexto verificado listo para inyectar en el prompt del LLM,
/// preservando las citas obligatorias `[Archivo.pdf - pág. X]`.
pub fn format_rag_context(results: &[SearchResult]) -> String {
    if results.is_empty() {
        return String::from(
            "CONTEXTO DOCUMENTAL LOCAL:\n\
             [SIN EVIDENCIA EN MANUALES LOCALES]\n\
             No se encontraron fragmentos relevantes en la biblioteca verificada. \
             Declarale explícitamente al usuario que el dato solicitado no consta en los manuales locales \
             y abstenete de inventar o extrapolar cifras o procedimientos críticos.",
        );
    }

    let mut out = String::from(
        "CONTEXTO DOCUMENTAL LOCAL VERIFICADO (responder únicamente con base en estos fragmentos \
         y citar literalmente cada fuente con su etiqueta exacta):\n",
    );

    for (idx, item) in results.iter().enumerate() {
        let _ = write!(
            out,
            "\n--- Fragmento #{} | Fuente obligatoria: {} | Ruta: {} ---\n{}\n",
            idx + 1,
            item.citation,
            item.rel_path,
            item.content.trim()
        );
    }

    out
}

fn read_user_version(conn: &Connection) -> Result<i32> {
    conn.pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
        .context("No se pudo consultar PRAGMA user_version en SQLite")
}

fn compute_sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn collect_supported_files(dir: &Path, acc: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(dir)
        .with_context(|| format!("No se pudo listar el directorio `{}`", dir.display()))?;

    for entry_res in entries {
        let entry = entry_res?;
        let path = entry.path();
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            collect_supported_files(&path, acc)?;
        } else if file_type.is_file() && is_supported_document(&path) {
            acc.push(path);
        }
    }

    Ok(())
}

fn portable_relative_path(base_dir: &Path, full_path: &Path) -> Result<String> {
    let rel = full_path.strip_prefix(base_dir).with_context(|| {
        format!(
            "La ruta `{}` no pertenece al directorio base `{}`",
            full_path.display(),
            base_dir.display()
        )
    })?;

    let parts: Vec<String> = rel
        .components()
        .filter_map(|comp| match comp {
            Component::Normal(os_str) => Some(os_str.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();

    Ok(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use lopdf::content::{Content, Operation};
    use lopdf::{Document, Object, Stream, dictionary};

    use super::*;

    struct TempDirGuard {
        path: PathBuf,
    }

    impl TempDirGuard {
        fn new(prefix: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let pid = std::process::id();
            let path = std::env::temp_dir().join(format!("ark_ai_{prefix}_{pid}_{nanos}"));
            fs::create_dir_all(&path).expect("debe crear directorio temporal de test");
            Self { path }
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn build_two_page_pdf(page1_text: &str, page2_text: &str) -> Vec<u8> {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        });
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! {
                "F1" => font_id,
            },
        });

        let make_page = |doc: &mut Document, text: &str| {
            let content = Content {
                operations: vec![
                    Operation::new("BT", vec![]),
                    Operation::new("Tf", vec!["F1".into(), 12.into()]),
                    Operation::new("Td", vec![50.into(), 700.into()]),
                    Operation::new("Tj", vec![Object::string_literal(text)]),
                    Operation::new("ET", vec![]),
                ],
            };
            let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
            doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "Contents" => content_id,
                "Resources" => resources_id,
                "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            })
        };

        let p1_id = make_page(&mut doc, page1_text);
        let p2_id = make_page(&mut doc, page2_text);

        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => vec![p1_id.into(), p2_id.into()],
                "Count" => 2,
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);

        let mut buffer = Vec::new();
        doc.save_to(&mut buffer).unwrap();
        buffer
    }

    #[test]
    fn formats_strict_citation_properly() {
        let citation = SourceCitation {
            file_name: "Manual_Primeros_Auxilios.pdf".to_string(),
            page: 42,
        };
        assert_eq!(
            citation.format_strict(),
            "[Manual_Primeros_Auxilios.pdf - pág. 42]"
        );
    }

    #[test]
    fn ingests_spanish_md_and_txt_and_matches_without_diacritics() {
        let tmp = TempDirGuard::new("diacritics");
        let docs_dir = tmp.path.join("biblioteca");
        let sub_dir = docs_dir.join("agua");
        fs::create_dir_all(&sub_dir).unwrap();

        fs::write(
            sub_dir.join("potabilizacion.md"),
            "# Guía Crítica\nLa potabilización del agua mediante hervor continuo durante 3 minutos en altura elimina bacterias y protozoos.",
        )
        .unwrap();

        fs::write(
            docs_dir.join("nudos.txt"),
            "El nudo as de guía permite formar una gaza fija segura para rescate.",
        )
        .unwrap();

        let db_path = tmp.path.join("knowledge.sqlite");
        let mut kb = KnowledgeBase::open(&db_path).unwrap();
        let report = kb.ingest_directory(&docs_dir).unwrap();

        assert_eq!(report.ingested, 2);
        assert_eq!(report.skipped, 0);
        assert_eq!(report.updated, 0);
        assert!(report.chunks_created >= 2);

        // Búsqueda sin tildes ("potabilizacion agua") debe hallar "potabilización del agua" en primer lugar.
        let results = kb.search_fts("potabilizacion agua", 5).unwrap();
        assert!(!results.is_empty());
        assert_eq!(results[0].filename, "potabilizacion.md");
        assert_eq!(results[0].rel_path, "agua/potabilizacion.md");
        assert_eq!(results[0].page_number, 1);
        assert_eq!(results[0].citation, "[potabilizacion.md - pág. 1]");
        assert!(results[0].content.contains("potabilización del agua"));
    }

    #[test]
    fn sha256_deduplication_skips_unchanged_files_and_replaces_modified_ones() {
        let tmp = TempDirGuard::new("dedup");
        let docs_dir = tmp.path.join("manuales");
        fs::create_dir_all(&docs_dir).unwrap();

        let doc_a = docs_dir.join("energia_solar.md");
        let doc_b = docs_dir.join("radio_vhf.txt");
        fs::write(
            &doc_a,
            "Regulador MPPT para baterías de ciclo profundo 12V.",
        )
        .unwrap();
        fs::write(
            &doc_b,
            "Canal 16 VHF marino en 156.800 MHz para emergencias.",
        )
        .unwrap();

        let mut kb = KnowledgeBase::open_in_memory().unwrap();

        let first = kb.ingest_directory(&docs_dir).unwrap();
        assert_eq!(first.ingested, 2);
        assert_eq!(first.skipped, 0);
        assert_eq!(first.chunks_created, 2);

        // Re-ingestar sin cambios: debe reportar skipped == 2 y no duplicar chunks.
        let second = kb.ingest_directory(&docs_dir).unwrap();
        assert_eq!(second.ingested, 0);
        assert_eq!(second.updated, 0);
        assert_eq!(second.skipped, 2);
        assert_eq!(second.chunks_created, 0);

        let count_chunks: i64 = kb
            .conn
            .query_row("SELECT COUNT(*) FROM chunks", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count_chunks, 2);

        // Modificar un archivo: debe actualizar solo ese documento y sincronizar FTS5.
        fs::write(&doc_a, "Banco de baterías LiFePO4 24V con BMS aislado.").unwrap();
        let third = kb.ingest_directory(&docs_dir).unwrap();
        assert_eq!(third.ingested, 0);
        assert_eq!(third.updated, 1);
        assert_eq!(third.skipped, 1);
        assert_eq!(third.chunks_created, 1);

        assert!(kb.search_fts("MPPT", 5).unwrap().is_empty());
        let updated_hits = kb.search_fts("LiFePO4", 5).unwrap();
        assert_eq!(updated_hits.len(), 1);
        assert_eq!(updated_hits[0].citation, "[energia_solar.md - pág. 1]");
    }

    #[test]
    fn sanitizes_hostile_fts5_queries_without_sql_syntax_errors() {
        let tmp = TempDirGuard::new("sanitize");
        let docs_dir = tmp.path.join("cuerdas");
        fs::create_dir_all(&docs_dir).unwrap();

        fs::write(
            docs_dir.join("cabuyeria.md"),
            "Instrucciones paso a paso sobre cómo hacer un nudo ballestrinque firme en poste.",
        )
        .unwrap();

        let mut kb = KnowledgeBase::open_in_memory().unwrap();
        kb.ingest_directory(&docs_dir).unwrap();

        let results = kb
            .search_fts("¿cómo hacer un nudo? -test: * \" (NOT) ^", 5)
            .expect("la query con símbolos especiales no debe lanzar error SQL FTS5");

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].citation, "[cabuyeria.md - pág. 1]");

        // Queries compuestas únicamente por signos o vacías devuelven lista vacía sin fallar.
        assert!(
            kb.search_fts("   --- *** : \"\" ???   ", 5)
                .unwrap()
                .is_empty()
        );
        assert!(kb.search_fts("", 5).unwrap().is_empty());
    }

    #[test]
    fn extracts_pdf_preserving_real_page_number_and_formats_rag_context() {
        let tmp = TempDirGuard::new("pdf_pages");
        let docs_dir = tmp.path.join("medicina");
        fs::create_dir_all(&docs_dir).unwrap();

        let pdf_bytes = build_two_page_pdf(
            "Indice general de primeros auxilios y evaluacion primaria.",
            "Aplicar torniquete arterial proximal ante hemorragia masiva en extremidades.",
        );
        fs::write(docs_dir.join("Trauma_Campo.pdf"), pdf_bytes).unwrap();

        let mut kb = KnowledgeBase::open_in_memory().unwrap();
        let report = kb.ingest_directory(&docs_dir).unwrap();
        assert_eq!(report.ingested, 1);

        let results = kb.search_fts("torniquete hemorragia", 3).unwrap();
        assert!(!results.is_empty());
        assert_eq!(results[0].page_number, 2);
        assert_eq!(results[0].citation, "[Trauma_Campo.pdf - pág. 2]");

        let context_block = format_rag_context(&results);
        assert!(context_block.contains("[Trauma_Campo.pdf - pág. 2]"));
        assert!(context_block.contains("torniquete arterial"));

        let empty_block = format_rag_context(&[]);
        assert!(empty_block.contains("SIN EVIDENCIA EN MANUALES LOCALES"));
    }

    #[test]
    fn open_read_only_queries_fts5_on_readonly_file_and_blocks_writes() {
        let tmp = TempDirGuard::new("read_only_usb");
        let docs_dir = tmp.path.join("biblioteca");
        fs::create_dir_all(&docs_dir).unwrap();
        fs::write(
            docs_dir.join("refugio.md"),
            "Construcción de refugio térmico con aislamiento vegetal seco.",
        )
        .unwrap();

        let db_path = tmp.path.join("knowledge.sqlite");
        {
            let mut writer_kb = KnowledgeBase::open(&db_path).unwrap();
            let ver = read_user_version(&writer_kb.conn).unwrap();
            assert_eq!(ver, SCHEMA_VERSION);
            writer_kb.ingest_directory(&docs_dir).unwrap();
        }

        // Marcar el archivo como solo lectura a nivel de sistema de archivos
        let mut perms = fs::metadata(&db_path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&db_path, perms).unwrap();

        let mut ro_kb = KnowledgeBase::open_read_only(&db_path).unwrap();
        let hits = ro_kb.search_fts("refugio termico", 3).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].citation, "[refugio.md - pág. 1]");

        // Cualquier intento de escritura sobre una instancia read-only debe ser rechazado
        fs::write(docs_dir.join("nuevo.md"), "Nuevo documento.").unwrap();
        assert!(ro_kb.ingest_directory(&docs_dir).is_err());

        drop(ro_kb);
        // Restaurar permiso de escritura para que TempDirGuard elimine el archivo en Windows
        #[allow(clippy::permissions_set_readonly_false)]
        {
            let mut writable = fs::metadata(&db_path).unwrap().permissions();
            writable.set_readonly(false);
            let _ = fs::set_permissions(&db_path, writable);
        }
    }

    #[test]
    fn rejects_incompatible_schema_user_version_in_open_and_open_read_only() {
        let tmp = TempDirGuard::new("bad_schema_version");
        let db_path = tmp.path.join("future_knowledge.sqlite");

        {
            let raw_conn = Connection::open(&db_path).unwrap();
            raw_conn.pragma_update(None, "user_version", 99).unwrap();
        }

        let err_rw = match KnowledgeBase::open(&db_path) {
            Ok(_) => panic!("open debe rechazar user_version=99"),
            Err(err) => err,
        };
        assert!(format!("{err_rw:#}").contains("99"));

        let err_ro = match KnowledgeBase::open_read_only(&db_path) {
            Ok(_) => panic!("open_read_only debe rechazar user_version=99"),
            Err(err) => err,
        };
        assert!(format!("{err_ro:#}").contains("99"));
    }

    #[test]
    fn migrates_v1_database_to_v2_and_allows_read_only_on_legacy_v1() {
        let tmp = TempDirGuard::new("migrate_v1_to_v2");
        let v1_ro_path = tmp.path.join("legacy_v1_readonly.sqlite");
        let v1_mig_path = tmp.path.join("legacy_v1_to_migrate.sqlite");

        // Construir manualmente una base legada v1 (sin tabla chunk_vectors y con user_version = 1)
        for path in [&v1_ro_path, &v1_mig_path] {
            let conn = Connection::open(path).unwrap();
            conn.execute_batch(SCHEMA_SQL).unwrap();
            conn.execute(
                "INSERT INTO documents (id, filename, rel_path, sha256, total_pages)
                 VALUES (1, 'primeros_auxilios.md', 'salud/primeros_auxilios.md', 'abc123', 1)",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO chunks (id, doc_id, page_number, chunk_index, content)
                 VALUES (1, 1, 1, 0, 'Aplicar presión directa y torniquete arterial ante hemorragia severa.')",
                [],
            )
            .unwrap();
            conn.pragma_update(None, "user_version", SCHEMA_VERSION_V1)
                .unwrap();
        }

        // 1) open_read_only sobre base v1 protegida contra escritura debe funcionar en FTS5 puro sin error
        let mut perms = fs::metadata(&v1_ro_path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&v1_ro_path, perms).unwrap();

        let ro_v1 = KnowledgeBase::open_read_only(&v1_ro_path).unwrap();
        assert_eq!(ro_v1.schema_version(), SCHEMA_VERSION_V1);
        assert!(!ro_v1.hybrid_search_available());

        // Tanto search como search_hybrid (vía fallback transparente) funcionan sobre v1 read-only
        let fts_hits = ro_v1.search("torniquete hemorragia", 3).unwrap();
        assert_eq!(fts_hits.len(), 1);
        assert_eq!(fts_hits[0].citation, "[primeros_auxilios.md - pág. 1]");

        let fallback_hits = ro_v1.search_hybrid("torniquete hemorragia", 3).unwrap();
        assert_eq!(fallback_hits.len(), 1);
        assert_eq!(fallback_hits[0].citation, "[primeros_auxilios.md - pág. 1]");
        drop(ro_v1);

        #[allow(clippy::permissions_set_readonly_false)]
        {
            let mut writable = fs::metadata(&v1_ro_path).unwrap().permissions();
            writable.set_readonly(false);
            let _ = fs::set_permissions(&v1_ro_path, writable);
        }

        // 2) open (modo escritura) sobre base v1 debe migrar limpiamente a v2 y poblar chunk_vectors
        let migrated = KnowledgeBase::open(&v1_mig_path).unwrap();
        assert_eq!(migrated.schema_version(), SCHEMA_VERSION);
        assert_eq!(read_user_version(&migrated.conn).unwrap(), SCHEMA_VERSION);
        assert!(migrated.hybrid_search_available());

        let hybrid_hits = migrated.search_hybrid("torniikete emorragia", 3).unwrap();
        assert_eq!(hybrid_hits.len(), 1);
        assert_eq!(hybrid_hits[0].citation, "[primeros_auxilios.md - pág. 1]");
    }

    #[test]
    fn search_hybrid_recovers_relevant_chunks_under_typos_and_preserves_exact_citations() {
        let tmp = TempDirGuard::new("hybrid_typos_rrf");
        let docs_dir = tmp.path.join("biblioteca");
        fs::create_dir_all(&docs_dir).unwrap();

        fs::write(
            docs_dir.join("potabilizacion.md"),
            "Protocolo de potabilización del agua mediante hervor continuo durante 3 minutos en gran altitud.",
        )
        .unwrap();
        fs::write(
            docs_dir.join("comunicaciones_vhf.md"),
            "Configuración de antena dipolo para radiofrecuencia VHF en canal de emergencia 156.8 MHz.",
        )
        .unwrap();
        fs::write(
            docs_dir.join("baterias_solares.md"),
            "Banco de baterías LiFePO4 de 12V conectado a controlador solar MPPT aislado.",
        )
        .unwrap();

        let mut kb = KnowledgeBase::open_in_memory().unwrap();
        kb.ingest_directory(&docs_dir).unwrap();
        assert_eq!(kb.schema_version(), SCHEMA_VERSION);
        assert!(kb.hybrid_search_available());

        // Consulta con múltiples typos ("potablizacion agau herbor") donde FTS5 estricto devuelve 0 resultados
        let typo_query = "potablizacion agau herbor";
        let strict_fts = kb.search_fts(typo_query, 5).unwrap();
        assert!(
            strict_fts.is_empty(),
            "FTS5 puro no coincide cuando todos los términos tienen errores de tipeo"
        );

        let hybrid_results = kb.search_hybrid(typo_query, 5).unwrap();
        assert!(!hybrid_results.is_empty());
        assert_eq!(hybrid_results[0].filename, "potabilizacion.md");
        assert_eq!(hybrid_results[0].citation, "[potabilizacion.md - pág. 1]");
    }

    #[test]
    fn ingest_bytes_indexes_markdown_and_pdf_purely_in_ram_and_clears() {
        let mut kb = KnowledgeBase::open_in_memory().unwrap();
        assert_eq!(kb.document_count(), 0);
        assert!(is_supported_filename("bitacora.md"));
        assert!(is_supported_filename("esquema.PDF"));
        assert!(!is_supported_filename("ejecutable.exe"));

        let info = kb
            .ingest_bytes(
                "bitacora_campo.md",
                "session/bitacora_campo.md",
                "Frecuencia local del repetidor táctico: 146.520 MHz simplex.".as_bytes(),
            )
            .unwrap();
        assert_eq!(info.filename, "bitacora_campo.md");
        assert_eq!(info.total_pages, 1);
        assert!(info.chunks_count >= 1);
        assert_eq!(kb.document_count(), 1);
        assert_eq!(kb.list_documents().unwrap().len(), 1);

        let hits = kb.search_hybrid("repetidor tactico 146.520", 3).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].citation, "[bitacora_campo.md - pág. 1]");

        let removed = kb.clear_all().unwrap();
        assert_eq!(removed, 1);
        assert_eq!(kb.document_count(), 0);
        assert!(kb.search_hybrid("146.520", 3).unwrap().is_empty());
    }
}
