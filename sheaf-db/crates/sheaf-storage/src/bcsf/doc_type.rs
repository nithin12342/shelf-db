// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// bcsf/doc_type.rs - array and JSON document storage for G30 and G31. The
// document type holds nested arrays and objects, encodes to a length-prefixed
// byte stream, and exposes array unnest and JSON path extraction.

/// One JSON-compatible value stored in a document field.
#[derive(Clone, Debug, PartialEq)]
pub enum DocValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Array(Vec<DocValue>),
    Object(Vec<(String, DocValue)>),
}

impl DocValue {
    /// Encode the value to a deterministic byte stream.
    pub fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Self::Null => out.push(0),
            Self::Bool(value) => {
                out.push(1);
                out.push(u8::from(*value));
            }
            Self::Int(value) => {
                out.push(2);
                out.extend_from_slice(&value.to_le_bytes());
            }
            Self::Float(value) => {
                out.push(3);
                out.extend_from_slice(&value.to_le_bytes());
            }
            Self::Text(text) => {
                out.push(4);
                encode_bytes(text.as_bytes(), out);
            }
            Self::Array(items) => {
                out.push(5);
                out.extend_from_slice(&(items.len() as u32).to_le_bytes());
                for item in items {
                    item.encode(out);
                }
            }
            Self::Object(entries) => {
                out.push(6);
                out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
                for (key, value) in entries {
                    encode_bytes(key.as_bytes(), out);
                    value.encode(out);
                }
            }
        }
    }

    pub fn decode(bytes: &[u8]) -> Result<(Self, usize), String> {
        let mut cursor = 0usize;
        let value = decode_at(bytes, &mut cursor)?;
        Ok((value, cursor))
    }
}

fn encode_bytes(bytes: &[u8], out: &mut Vec<u8>) {
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn read_len(bytes: &[u8], cursor: &mut usize) -> Result<usize, String> {
    if *cursor + 4 > bytes.len() {
        return Err("truncated document length".into());
    }
    let mut raw = [0u8; 4];
    raw.copy_from_slice(&bytes[*cursor..*cursor + 4]);
    *cursor += 4;
    Ok(u32::from_le_bytes(raw) as usize)
}

fn read_text(bytes: &[u8], cursor: &mut usize) -> Result<String, String> {
    let len = read_len(bytes, cursor)?;
    if *cursor + len > bytes.len() {
        return Err("truncated document text".into());
    }
    let text = String::from_utf8(bytes[*cursor..*cursor + len].to_vec())
        .map_err(|error| error.to_string())?;
    *cursor += len;
    Ok(text)
}

fn decode_at(bytes: &[u8], cursor: &mut usize) -> Result<DocValue, String> {
    if *cursor >= bytes.len() {
        return Err("truncated document tag".into());
    }
    let tag = bytes[*cursor];
    *cursor += 1;
    match tag {
        0 => Ok(DocValue::Null),
        1 => {
            if *cursor >= bytes.len() {
                return Err("truncated document bool".into());
            }
            let value = bytes[*cursor] != 0;
            *cursor += 1;
            Ok(DocValue::Bool(value))
        }
        2 => {
            if *cursor + 8 > bytes.len() {
                return Err("truncated document int".into());
            }
            let mut raw = [0u8; 8];
            raw.copy_from_slice(&bytes[*cursor..*cursor + 8]);
            *cursor += 8;
            Ok(DocValue::Int(i64::from_le_bytes(raw)))
        }
        3 => {
            if *cursor + 8 > bytes.len() {
                return Err("truncated document float".into());
            }
            let mut raw = [0u8; 8];
            raw.copy_from_slice(&bytes[*cursor..*cursor + 8]);
            *cursor += 8;
            Ok(DocValue::Float(f64::from_le_bytes(raw)))
        }
        4 => Ok(DocValue::Text(read_text(bytes, cursor)?)),
        5 => {
            let len = read_len(bytes, cursor)?;
            let mut items = Vec::with_capacity(len);
            for _ in 0..len {
                items.push(decode_at(bytes, cursor)?);
            }
            Ok(DocValue::Array(items))
        }
        6 => {
            let len = read_len(bytes, cursor)?;
            let mut entries = Vec::with_capacity(len);
            for _ in 0..len {
                let key = read_text(bytes, cursor)?;
                entries.push((key, decode_at(bytes, cursor)?));
            }
            Ok(DocValue::Object(entries))
        }
        other => Err(format!("unknown document tag {other}")),
    }
}

/// UNNEST: expand an array value into its elements. A non-array returns one
/// value unchanged.
pub fn unnest(value: &DocValue) -> Vec<DocValue> {
    match value {
        DocValue::Array(items) => items.clone(),
        other => vec![other.clone()],
    }
}

/// JSON path extraction: dotted object keys and numeric array indices, for
/// example `items.0.name`. A missing path returns None.
pub fn json_extract(value: &DocValue, path: &str) -> Option<DocValue> {
    let mut current = value;
    for segment in path.split('.').filter(|s| !s.is_empty()) {
        current = match current {
            DocValue::Object(entries) => entries
                .iter()
                .find(|(key, _)| key == segment)
                .map(|(_, nested)| nested)?,
            DocValue::Array(items) => {
                let index: usize = segment.parse().ok()?;
                items.get(index)?
            }
            _ => return None,
        };
    }
    Some(current.clone())
}

/// JSON object update: replace or insert one top-level path in an object.
pub fn json_set(value: &DocValue, key: &str, new_value: DocValue) -> Result<DocValue, String> {
    match value {
        DocValue::Object(entries) => {
            let mut next = entries.clone();
            match next.iter_mut().find(|(existing, _)| existing == key) {
                Some((_, slot)) => *slot = new_value,
                None => next.push((key.to_owned(), new_value)),
            }
            Ok(DocValue::Object(next))
        }
        _ => Err(format!("json_set requires an object, got {value:?}")),
    }
}
