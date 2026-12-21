// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// lsp/partition_spec.rs - persisted range, hash, and time partition metadata
// for G50. Routing is deterministic and every spec encodes to its own bytes.

/// Declarative partition clause stored with the dataset.
#[derive(Clone, Debug, PartialEq)]
pub enum PartitionSpec {
    /// Sorted upper bounds on a string key. The first bucket holds keys at or
    /// below the first bound; the last bucket holds the rest.
    Range { bounds: Vec<String> },
    /// FNV-1a hash modulo `partitions`.
    Hash { partitions: usize },
    /// Time buckets of width `step` from `origin` over `partitions` ids.
    Time { step: i64, origin: i64, partitions: usize },
}

impl PartitionSpec {
    pub fn partition_count(&self) -> usize {
        match self {
            Self::Range { bounds } => bounds.len() + 1,
            Self::Hash { partitions } => *partitions,
            Self::Time { partitions, .. } => *partitions,
        }
    }

    /// Route one key to a partition index in [0, partition_count()).
    pub fn route(&self, key: &str) -> Result<usize, String> {
        match self {
            Self::Range { bounds } => {
                for (index, bound) in bounds.iter().enumerate() {
                    if key <= bound.as_str() {
                        return Ok(index);
                    }
                }
                Ok(bounds.len())
            }
            Self::Hash { partitions } => {
                if *partitions == 0 {
                    return Err("hash partition count must be positive".into());
                }
                let mut hash = 0xcbf2_9ce4_8422_2325u64;
                for byte in key.as_bytes() {
                    hash ^= *byte as u64;
                    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                }
                Ok((hash % *partitions as u64) as usize)
            }
            Self::Time { step, origin, partitions } => {
                if *step <= 0 || *partitions == 0 {
                    return Err("time partition needs a positive step and count".into());
                }
                let timestamp: i64 = key
                    .parse()
                    .map_err(|_| format!("time partition key is not an integer: {key}"))?;
                let index = (timestamp - origin).div_euclid(*step);
                Ok(index.rem_euclid(*partitions as i64) as usize)
            }
        }
    }

    /// Encode the specification to a tagged byte stream.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Self::Range { bounds } => {
                out.push(0);
                out.extend_from_slice(&(bounds.len() as u32).to_le_bytes());
                for bound in bounds {
                    out.extend_from_slice(&(bound.len() as u32).to_le_bytes());
                    out.extend_from_slice(bound.as_bytes());
                }
            }
            Self::Hash { partitions } => {
                out.push(1);
                out.extend_from_slice(&(*partitions as u32).to_le_bytes());
            }
            Self::Time { step, origin, partitions } => {
                out.push(2);
                out.extend_from_slice(&step.to_le_bytes());
                out.extend_from_slice(&origin.to_le_bytes());
                out.extend_from_slice(&(*partitions as u32).to_le_bytes());
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.is_empty() {
            return Err("empty partition spec".into());
        }
        match bytes[0] {
            0 => {
                let count = u32::from_le_bytes(read4(bytes, 1)?) as usize;
                let mut cursor = 5usize;
                let mut bounds = Vec::with_capacity(count);
                for _ in 0..count {
                    let len = u32::from_le_bytes(read4(bytes, cursor)?) as usize;
                    cursor += 4;
                    if cursor + len > bytes.len() {
                        return Err("truncated range partition bound".into());
                    }
                    bounds.push(
                        String::from_utf8(bytes[cursor..cursor + len].to_vec())
                            .map_err(|error| error.to_string())?,
                    );
                    cursor += len;
                }
                Ok(Self::Range { bounds })
            }
            1 => {
                let partitions = u32::from_le_bytes(read4(bytes, 1)?) as usize;
                Ok(Self::Hash { partitions })
            }
            2 => {
                let step = i64::from_le_bytes(read8(bytes, 1)?);
                let origin = i64::from_le_bytes(read8(bytes, 9)?);
                let partitions = u32::from_le_bytes(read4(bytes, 17)?) as usize;
                Ok(Self::Time { step, origin, partitions })
            }
            other => Err(format!("unknown partition spec tag {other}")),
        }
    }
}

fn read4(bytes: &[u8], at: usize) -> Result<[u8; 4], String> {
    if at + 4 > bytes.len() {
        return Err("truncated partition spec field".into());
    }
    Ok(bytes[at..at + 4].try_into().expect("four bytes"))
}

fn read8(bytes: &[u8], at: usize) -> Result<[u8; 8], String> {
    if at + 8 > bytes.len() {
        return Err("truncated partition spec field".into());
    }
    Ok(bytes[at..at + 8].try_into().expect("eight bytes"))
}
