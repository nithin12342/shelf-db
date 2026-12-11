// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D3. Storage codec ids and fused-scan errors.

pub mod ids {
    /// Bit packing at one to 64 bits.
    pub const BITPACK: u8 = 1;
    /// Frame of reference plus bit packing.
    pub const FOR: u8 = 2;
    /// Adaptive lossless decimal floats.
    pub const ALP: u8 = 3;
    /// Fast static symbol table for strings.
    pub const FSST: u8 = 4;
    /// Run-length encoding.
    pub const RLE: u8 = 5;
}

/// A named failure from a storage fused scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FusionError {
    /// No reader exists for this codec id.
    UnknownCodec(u8),
    /// The slab bytes are truncated or carry a bad header.
    Corrupt(&'static str),
    /// Caller scratch is too small for one string.
    NeedsLargerScratch(usize),
    /// The scan asked for a different value type.
    WrongType(&'static str),
}

impl std::fmt::Display for FusionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FusionError::UnknownCodec(id) => write!(f, "no fusion reader for codec id {id}"),
            FusionError::Corrupt(reason) => write!(f, "fusion scan: {reason}"),
            FusionError::NeedsLargerScratch(size) => {
                write!(f, "fusion scan needs {size} scratch bytes")
            }
            FusionError::WrongType(name) => write!(f, "fusion scan cannot yield {name}"),
        }
    }
}

impl std::error::Error for FusionError {}

