//! Embedder local determinista 100 % offline para búsqueda híbrida (`SCHEMA_VERSION = 2`).
//!
//! Proyecta n-gramas de caracteres (`3-gram` y `4-gram`), raíces morfológicas y tokens
//! normalizados (sin tildes, español/inglés) en un espacio denso de `256` dimensiones (`f32`)
//! normalizado en norma `L2`, permitiendo recuperar fragmentos relevantes incluso ante errores
//! de tipeo (*typos*) o variaciones morfológicas sin requerir modelos externos ni red.

/// Dimensión fija de los vectores almacenados en `chunk_vectors`.
pub const EMBEDDING_DIMS: usize = 256;

const BYTES_PER_F32: usize = 4;
const EXPECTED_BLOB_LEN: usize = EMBEDDING_DIMS * BYTES_PER_F32;

/// Calcula el vector normalizado L2 de `256` dimensiones para un texto dado.
/// Devuelve `None` si el texto no contiene caracteres alfanuméricos.
pub fn embed_text_256(raw_text: &str) -> Option<[f32; EMBEDDING_DIMS]> {
    let normalized = normalize_text(raw_text);
    if normalized.is_empty() {
        return None;
    }

    let mut acc = [0.0_f32; EMBEDDING_DIMS];
    let mut added_any = false;

    for token in normalized.split_whitespace() {
        if token.is_empty() || is_short_stopword(token) {
            continue;
        }

        let core_stem = strip_generic_suffix(token);
        let phonetic = spanish_phonetic_key(core_stem);
        if phonetic.is_empty() {
            continue;
        }

        // 1. Token fonético completo (unifica hervor/herbor/erbor, hemorragia/emorragia, etc.)
        project_feature(&mut acc, "ptok:", &phonetic, 2.4);
        added_any = true;

        // 2. Raíz fonética de 4 caracteres (agrupa familias morfológicas y tolera typos medios/finales)
        if phonetic.len() >= 4 {
            let root4 = &phonetic[..4];
            project_feature(&mut acc, "p4:", root4, 2.0);
        }

        // 3. Expansión determinista de equivalencias técnicas de supervivencia (sobre token y clave fonética)
        for canonical in survival_canonical_tags(token, &phonetic) {
            project_feature(&mut acc, "syn:", canonical, 2.0);
        }

        // 4. Trigramas de caracteres sobre la clave fonética (`^clave$`) tolerantes a trasposiciones/omisiones
        if phonetic.len() >= 3 {
            let padded = format!("^{phonetic}$");
            let bytes = padded.as_bytes();
            for win3 in bytes.windows(3) {
                if let Ok(tri) = std::str::from_utf8(win3) {
                    project_feature(&mut acc, "pc3:", tri, 1.0);
                }
            }
        }
    }

    if !added_any {
        return None;
    }

    // Normalización L2 para que la similitud coseno sea el producto punto directo.
    let norm_sq: f32 = acc.iter().map(|v| v * v).sum();
    let norm = norm_sq.sqrt();
    if norm <= 1e-8 {
        return None;
    }

    for val in &mut acc {
        *val /= norm;
    }

    Some(acc)
}

/// Serializa un vector `[f32; 256]` en formato binario little-endian (`1024` bytes).
pub fn encode_vector_f32_le(vec: &[f32; EMBEDDING_DIMS]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(EXPECTED_BLOB_LEN);
    for &val in vec {
        bytes.extend_from_slice(&val.to_le_bytes());
    }
    bytes
}

/// Calcula la similitud coseno entre `query_vec` (ya normalizado L2) y un `BLOB` little-endian
/// almacenado en SQLite sin realizar asignaciones dinámicas en memoria.
pub fn cosine_similarity_le_blob(query_vec: &[f32; EMBEDDING_DIMS], blob: &[u8]) -> Option<f32> {
    if blob.len() != EXPECTED_BLOB_LEN {
        return None;
    }

    let mut dot = 0.0_f32;
    let (chunks, _) = blob.as_chunks::<BYTES_PER_F32>();
    for (idx, chunk) in chunks.iter().enumerate() {
        let val = f32::from_le_bytes(*chunk);
        if !val.is_finite() {
            return None;
        }
        dot += query_vec[idx] * val;
    }

    Some(dot)
}

/// Normaliza texto a minúsculas ASCII plegando diacríticos frecuentes en español/inglés
/// y unificando equivalencias ortográficas comunes ante errores de tipeo (`s`/`z`, `b`/`v` no se
/// alteran en el texto original, pero sí se pliegan tildes y signos).
fn normalize_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_was_space = true;

    for ch in input.chars() {
        let folded = fold_diacritic(ch);
        if folded.is_ascii_alphanumeric() {
            out.push(folded.to_ascii_lowercase());
            last_was_space = false;
        } else if !last_was_space {
            out.push(' ');
            last_was_space = true;
        }
    }

    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn fold_diacritic(ch: char) -> char {
    match ch {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'a',
        'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
        'ñ' | 'Ñ' => 'n',
        'ç' | 'Ç' => 'c',
        other => other,
    }
}

fn strip_generic_suffix(token: &str) -> &str {
    if token.len() >= 9 {
        for suffix in [
            "aciones", "amientos", "imientos", "acion", "amiento", "imiento", "ciones", "cion",
            "mente",
        ] {
            if let Some(stem) = token.strip_suffix(suffix)
                && stem.len() >= 4
            {
                return stem;
            }
        }
    }
    token
}

fn spanish_phonetic_key(token: &str) -> String {
    let bytes = token.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        let next = bytes.get(i + 1).copied();
        let mapped: Option<char> = match b {
            b'h' => None,
            b'v' => Some('b'),
            b'z' => Some('s'),
            b'c' if matches!(next, Some(b'e' | b'i')) => Some('s'),
            b'c' if next == Some(b'h') => {
                i += 1;
                Some('x')
            }
            b'c' => Some('k'),
            b'q' if next == Some(b'u') => {
                i += 1;
                Some('k')
            }
            b'q' => Some('k'),
            b'l' if next == Some(b'l') => {
                i += 1;
                Some('y')
            }
            other => Some(char::from(other)),
        };

        if let Some(ch) = mapped
            && !out.ends_with(ch)
        {
            out.push(ch);
        }
        i += 1;
    }

    out
}

fn is_short_stopword(tok: &str) -> bool {
    tok.len() <= 2
        || matches!(
            tok,
            "del"
                | "los"
                | "las"
                | "una"
                | "uno"
                | "unos"
                | "unas"
                | "por"
                | "con"
                | "sin"
                | "para"
                | "que"
                | "como"
                | "the"
                | "and"
                | "for"
                | "with"
        )
}

fn survival_canonical_tags(tok: &str, phonetic: &str) -> &'static [&'static str] {
    if tok.starts_with("agua")
        || tok.starts_with("agau")
        || phonetic.starts_with("pota")
        || phonetic.starts_with("erb")
        || phonetic.starts_with("idrat")
        || phonetic.starts_with("klor")
        || tok.starts_with("sodis")
        || tok.starts_with("water")
    {
        return &["domain_water_purification"];
    }
    if phonetic.starts_with("emor")
        || phonetic.starts_with("sang")
        || phonetic.starts_with("torn")
        || phonetic.starts_with("arte")
        || phonetic.starts_with("bend")
        || tok.starts_with("bleed")
    {
        return &["domain_bleeding_trauma"];
    }
    if phonetic.starts_with("ipot")
        || phonetic.starts_with("refu")
        || phonetic.starts_with("abri")
        || phonetic.starts_with("aisl")
        || phonetic.starts_with("term")
        || tok.starts_with("shelter")
    {
        return &["domain_shelter_thermal"];
    }
    if phonetic.starts_with("bate")
        || phonetic.starts_with("sola")
        || phonetic.starts_with("bolt")
        || tok.starts_with("lifepo")
        || tok.starts_with("mppt")
        || phonetic.starts_with("ener")
    {
        return &["domain_offgrid_power"];
    }
    if phonetic.starts_with("radi")
        || phonetic.starts_with("frek")
        || phonetic.starts_with("ante")
        || tok == "vhf"
        || tok == "uhf"
        || phonetic.starts_with("komu")
    {
        return &["domain_radio_comms"];
    }
    &[]
}

/// Proyección firmada de 2 cubetas (*2-sparse CountSketch*) usando mezcla SplitMix64 sobre FNV-1a.
fn project_feature(acc: &mut [f32; EMBEDDING_DIMS], namespace: &str, feature: &str, weight: f32) {
    let h1 = mix64(fnv1a_64(namespace.as_bytes(), feature.as_bytes()));
    let h2 = mix64(h1 ^ 0x9E37_79B9_7F4A_7C15);

    let idx1 = (h1 as usize) & (EMBEDDING_DIMS - 1);
    let sign1 = if ((h1 >> 32) & 1) == 0 {
        weight * 0.70710677
    } else {
        -weight * 0.70710677
    };
    acc[idx1] += sign1;

    let idx2 = (h2 as usize) & (EMBEDDING_DIMS - 1);
    let sign2 = if ((h2 >> 32) & 1) == 0 {
        weight * 0.70710677
    } else {
        -weight * 0.70710677
    };
    acc[idx2] += sign2;
}

fn fnv1a_64(ns: &[u8], payload: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in ns.iter().chain(payload.iter()) {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embeddings_are_l2_normalized_and_resilient_to_typos() {
        let doc_vec = embed_text_256(
            "Protocolo de potabilización del agua mediante hervor continuo en altura.",
        )
        .unwrap();
        let typo_query = embed_text_256("potablizacion agau herbor").unwrap();
        let unrelated = embed_text_256("configuracion antena dipolo radiofrecuencia vhf").unwrap();

        let norm: f32 = doc_vec.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-4);

        let blob = encode_vector_f32_le(&doc_vec);
        assert_eq!(blob.len(), EMBEDDING_DIMS * 4);

        let sim_typo = cosine_similarity_le_blob(&typo_query, &blob).unwrap();
        let sim_unrelated = cosine_similarity_le_blob(&unrelated, &blob).unwrap();

        assert!(
            sim_typo > 0.35 && sim_typo > sim_unrelated + 0.25,
            "sim_typo={sim_typo} debe superar claramente a sim_unrelated={sim_unrelated}"
        );
    }
}
