// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// bcsf/sketch_state.rs - persisted approximate and bitmap state for G07,
// G39, and G40. Registers, bitmaps, Bloom bits, and count-min counters encode
// with a checksum so a corrupted state fails the load.

use blake3::Hasher;

/// Persisted sketch state variants.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchState {
    HyperLogLog(Vec<u8>),
    Bitmap(Vec<u64>),
    Bloom { bits: Vec<u8>, hashes: u8 },
    CountMin { width: u32, depth: u32, counters: Vec<u64> },
}

impl SketchState {
    pub fn encoding(&self) -> Vec<u8> {
        let mut out = vec![Self::kind_tag(self)];
        match self {
            Self::HyperLogLog(registers) => {
                out.extend_from_slice(&(registers.len() as u32).to_le_bytes());
                out.extend_from_slice(registers);
            }
            Self::Bitmap(ids) => {
                out.extend_from_slice(&(ids.len() as u32).to_le_bytes());
                for id in ids {
                    out.extend_from_slice(&id.to_le_bytes());
                }
            }
            Self::Bloom { bits, hashes } => {
                out.push(*hashes);
                out.extend_from_slice(&(bits.len() as u32).to_le_bytes());
                out.extend_from_slice(bits);
            }
            Self::CountMin { width, depth, counters } => {
                out.extend_from_slice(&width.to_le_bytes());
                out.extend_from_slice(&depth.to_le_bytes());
                out.extend_from_slice(&(counters.len() as u32).to_le_bytes());
                for counter in counters {
                    out.extend_from_slice(&counter.to_le_bytes());
                }
            }
        }
        out
    }

    fn kind_tag(state: &Self) -> u8 {
        match state {
            Self::HyperLogLog(_) => 0,
            Self::Bitmap(_) => 1,
            Self::Bloom { .. } => 2,
            Self::CountMin { .. } => 3,
        }
    }

    /// Wrap the encoding with a 32-byte BLAKE3 checksum.
    pub fn persist(&self) -> Vec<u8> {
        let body = self.encoding();
        let mut hasher = Hasher::new();
        hasher.update(&body);
        let digest = hasher.finalize();
        let mut out = body;
        out.extend_from_slice(digest.as_bytes());
        out
    }

    pub fn load(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() <= 32 {
            return Err("sketch state is shorter than its checksum".into());
        }
        let (body, checksum) = bytes.split_at(bytes.len() - 32);
        let mut hasher = Hasher::new();
        hasher.update(body);
        if hasher.finalize().as_bytes() != checksum {
            return Err("sketch state checksum mismatch".into());
        }
        Self::decode(body)
    }

    fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.is_empty() {
            return Err("empty sketch state".into());
        }
        let tag = bytes[0];
        let body = &bytes[1..];
        match tag {
            0 => {
                let (len, rest) = read_len(body)?;
                if rest.len() != len {
                    return Err("HyperLogLog register length mismatch".into());
                }
                Ok(Self::HyperLogLog(rest.to_vec()))
            }
            1 => {
                let (len, rest) = read_len(body)?;
                if rest.len() != len * 8 {
                    return Err("bitmap length mismatch".into());
                }
                let mut ids = Vec::with_capacity(len);
                for chunk in rest.chunks_exact(8) {
                    let mut raw = [0u8; 8];
                    raw.copy_from_slice(chunk);
                    ids.push(u64::from_le_bytes(raw));
                }
                Ok(Self::Bitmap(ids))
            }
            2 => {
                if body.len() < 5 {
                    return Err("truncated Bloom state".into());
                }
                let hashes = body[0];
                let (len, rest) = read_len(&body[1..])?;
                if rest.len() != len {
                    return Err("Bloom bit length mismatch".into());
                }
                Ok(Self::Bloom { bits: rest.to_vec(), hashes })
            }
            3 => {
                if body.len() < 12 {
                    return Err("truncated count-min state".into());
                }
                let width = u32::from_le_bytes(body[0..4].try_into().expect("width"));
                let depth = u32::from_le_bytes(body[4..8].try_into().expect("depth"));
                let count = u32::from_le_bytes(body[8..12].try_into().expect("count")) as usize;
                let rest = &body[12..];
                if rest.len() != count * 8 {
                    return Err("count-min counter length mismatch".into());
                }
                let mut counters = Vec::with_capacity(count);
                for chunk in rest.chunks_exact(8) {
                    let mut raw = [0u8; 8];
                    raw.copy_from_slice(chunk);
                    counters.push(u64::from_le_bytes(raw));
                }
                Ok(Self::CountMin { width, depth, counters })
            }
            other => Err(format!("unknown sketch state tag {other}")),
        }
    }
}

fn read_len(bytes: &[u8]) -> Result<(usize, &[u8]), String> {
    if bytes.len() < 4 {
        return Err("truncated sketch length".into());
    }
    let len = u32::from_le_bytes(bytes[0..4].try_into().expect("length")) as usize;
    Ok((len, &bytes[4..]))
}
