// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// bcsf/collection.rs - persisted hash, list, stream, and sorted-set storage
// for G48 and G54. The state encodes to bytes and decodes with explicit
// truncation errors.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum StoredCollection {
    Hash(BTreeMap<String, String>),
    List(Vec<String>),
    Stream(Vec<(u64, String)>),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollectionState {
    pub collections: BTreeMap<String, StoredCollection>,
    pub sorted_sets: BTreeMap<String, BTreeMap<String, f64>>,
}

fn put_str(text: &str, out: &mut Vec<u8>) {
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
}

fn take_str(bytes: &[u8], cursor: &mut usize) -> Result<String, String> {
    if *cursor + 4 > bytes.len() {
        return Err("truncated collection length".into());
    }
    let mut raw = [0u8; 4];
    raw.copy_from_slice(&bytes[*cursor..*cursor + 4]);
    let len = u32::from_le_bytes(raw) as usize;
    *cursor += 4;
    if *cursor + len > bytes.len() {
        return Err("truncated collection text".into());
    }
    let text = String::from_utf8(bytes[*cursor..*cursor + len].to_vec())
        .map_err(|error| error.to_string())?;
    *cursor += len;
    Ok(text)
}

impl CollectionState {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(self.collections.len() as u32).to_le_bytes());
        for (name, collection) in &self.collections {
            put_str(name, &mut out);
            match collection {
                StoredCollection::Hash(map) => {
                    out.push(0);
                    out.extend_from_slice(&(map.len() as u32).to_le_bytes());
                    for (field, value) in map {
                        put_str(field, &mut out);
                        put_str(value, &mut out);
                    }
                }
                StoredCollection::List(items) => {
                    out.push(1);
                    out.extend_from_slice(&(items.len() as u32).to_le_bytes());
                    for item in items {
                        put_str(item, &mut out);
                    }
                }
                StoredCollection::Stream(entries) => {
                    out.push(2);
                    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
                    for (id, value) in entries {
                        out.extend_from_slice(&id.to_le_bytes());
                        put_str(value, &mut out);
                    }
                }
            }
        }
        out.extend_from_slice(&(self.sorted_sets.len() as u32).to_le_bytes());
        for (name, scores) in &self.sorted_sets {
            put_str(name, &mut out);
            out.extend_from_slice(&(scores.len() as u32).to_le_bytes());
            for (member, score) in scores {
                put_str(member, &mut out);
                out.extend_from_slice(&score.to_le_bytes());
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let mut cursor = 0usize;
        let mut state = CollectionState::default();
        let collection_count = read_u32(bytes, &mut cursor)?;
        for _ in 0..collection_count {
            let name = take_str(bytes, &mut cursor)?;
            if cursor >= bytes.len() {
                return Err("truncated collection kind".into());
            }
            let kind = bytes[cursor];
            cursor += 1;
            let item_count = read_u32(bytes, &mut cursor)?;
            let collection = match kind {
                0 => {
                    let mut map = BTreeMap::new();
                    for _ in 0..item_count {
                        let field = take_str(bytes, &mut cursor)?;
                        let value = take_str(bytes, &mut cursor)?;
                        map.insert(field, value);
                    }
                    StoredCollection::Hash(map)
                }
                1 => {
                    let mut items = Vec::with_capacity(item_count);
                    for _ in 0..item_count {
                        items.push(take_str(bytes, &mut cursor)?);
                    }
                    StoredCollection::List(items)
                }
                2 => {
                    let mut entries = Vec::with_capacity(item_count);
                    for _ in 0..item_count {
                        if cursor + 8 > bytes.len() {
                            return Err("truncated stream id".into());
                        }
                        let mut id_raw = [0u8; 8];
                        id_raw.copy_from_slice(&bytes[cursor..cursor + 8]);
                        cursor += 8;
                        let value = take_str(bytes, &mut cursor)?;
                        entries.push((u64::from_le_bytes(id_raw), value));
                    }
                    StoredCollection::Stream(entries)
                }
                other => return Err(format!("unknown collection kind {other}")),
            };
            state.collections.insert(name, collection);
        }
        let sorted_count = read_u32(bytes, &mut cursor)?;
        for _ in 0..sorted_count {
            let name = take_str(bytes, &mut cursor)?;
            let member_count = read_u32(bytes, &mut cursor)?;
            let mut map = BTreeMap::new();
            for _ in 0..member_count {
                let member = take_str(bytes, &mut cursor)?;
                if cursor + 8 > bytes.len() {
                    return Err("truncated sorted-set score".into());
                }
                let mut score_raw = [0u8; 8];
                score_raw.copy_from_slice(&bytes[cursor..cursor + 8]);
                cursor += 8;
                map.insert(member, f64::from_le_bytes(score_raw));
            }
            state.sorted_sets.insert(name, map);
        }
        Ok(state)
    }
}

fn read_u32(bytes: &[u8], cursor: &mut usize) -> Result<usize, String> {
    if *cursor + 4 > bytes.len() {
        return Err("truncated collection count".into());
    }
    let mut raw = [0u8; 4];
    raw.copy_from_slice(&bytes[*cursor..*cursor + 4]);
    *cursor += 4;
    Ok(u32::from_le_bytes(raw) as usize)
}
