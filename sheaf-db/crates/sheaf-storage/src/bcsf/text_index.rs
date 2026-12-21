// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// bcsf/text_index.rs - persisted text index for G41. The index maps each
// token to the sorted document ids that hold it, with a checksummed encoding.

use blake3::Hasher;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextIndexState {
    pub document_count: usize,
    pub lengths: Vec<usize>,
    pub postings: BTreeMap<String, BTreeSet<usize>>,
}

impl TextIndexState {
    /// Build the index from already tokenized documents.
    pub fn from_tokens(documents: &[Vec<String>]) -> Self {
        let mut postings: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        let mut lengths = Vec::with_capacity(documents.len());
        for (doc, tokens) in documents.iter().enumerate() {
            lengths.push(tokens.len());
            for token in tokens {
                postings.entry(token.clone()).or_default().insert(doc);
            }
        }
        Self { document_count: documents.len(), lengths, postings }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(self.document_count as u32).to_le_bytes());
        out.extend_from_slice(&(self.lengths.len() as u32).to_le_bytes());
        for length in &self.lengths {
            out.extend_from_slice(&(*length as u32).to_le_bytes());
        }
        out.extend_from_slice(&(self.postings.len() as u32).to_le_bytes());
        for (term, docs) in &self.postings {
            out.extend_from_slice(&(term.len() as u32).to_le_bytes());
            out.extend_from_slice(term.as_bytes());
            out.extend_from_slice(&(docs.len() as u32).to_le_bytes());
            for doc in docs {
                out.extend_from_slice(&(*doc as u32).to_le_bytes());
            }
        }
        out
    }

    pub fn persist(&self) -> Vec<u8> {
        let body = self.encode();
        let mut hasher = Hasher::new();
        hasher.update(&body);
        let mut out = body;
        out.extend_from_slice(hasher.finalize().as_bytes());
        out
    }

    pub fn load(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() <= 32 {
            return Err("text index is shorter than its checksum".into());
        }
        let (body, checksum) = bytes.split_at(bytes.len() - 32);
        let mut hasher = Hasher::new();
        hasher.update(body);
        if hasher.finalize().as_bytes() != checksum {
            return Err("text index checksum mismatch".into());
        }
        let mut cursor = 0usize;
        let document_count = read_u32(body, &mut cursor)? as usize;
        let length_count = read_u32(body, &mut cursor)? as usize;
        let mut lengths = Vec::with_capacity(length_count);
        for _ in 0..length_count {
            lengths.push(read_u32(body, &mut cursor)? as usize);
        }
        let term_count = read_u32(body, &mut cursor)? as usize;
        let mut postings = BTreeMap::new();
        for _ in 0..term_count {
            let term_len = read_u32(body, &mut cursor)? as usize;
            if cursor + term_len > body.len() {
                return Err("truncated text index term".into());
            }
            let term = String::from_utf8(body[cursor..cursor + term_len].to_vec())
                .map_err(|error| error.to_string())?;
            cursor += term_len;
            let doc_count = read_u32(body, &mut cursor)? as usize;
            let mut docs = BTreeSet::new();
            for _ in 0..doc_count {
                docs.insert(read_u32(body, &mut cursor)? as usize);
            }
            postings.insert(term, docs);
        }
        Ok(Self { document_count, lengths, postings })
    }
}

fn read_u32(bytes: &[u8], cursor: &mut usize) -> Result<u32, String> {
    if *cursor + 4 > bytes.len() {
        return Err("truncated text index field".into());
    }
    let value = u32::from_le_bytes(bytes[*cursor..*cursor + 4].try_into().expect("u32"));
    *cursor += 4;
    Ok(value)
}
