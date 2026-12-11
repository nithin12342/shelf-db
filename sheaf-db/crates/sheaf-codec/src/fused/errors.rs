// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D3. Codec ids and explicit fused-scan errors.

use crate::error::CodecError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FusedError {
    /// No fused reader exists for this codec id.
    UnknownCodec(u8),
    /// The encoded bytes are truncated or carry a bad header.
    Corrupt(&'static str),
    /// The caller scratch is too small for one decoded string.
    NeedsLargerScratch(usize),
    /// The scan asked for a different value type than the block holds.
    WrongType(&'static str),
}

impl std::fmt::Display for FusedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FusedError::UnknownCodec(id) => write!(f, "no fused reader for codec id {id}"),
            FusedError::Corrupt(reason) => write!(f, "fused scan: {reason}"),
            FusedError::NeedsLargerScratch(size) => {
                write!(f, "fused scan needs {size} scratch bytes")
            }
            FusedError::WrongType(name) => write!(f, "fused scan cannot yield {name}"),
        }
    }
}

impl std::error::Error for FusedError {}

impl From<CodecError> for FusedError {
    fn from(error: CodecError) -> Self {
        FusedError::Corrupt(match error {
            CodecError::Corrupt(reason) => reason,
            _ => "codec error",
        })
    }
}

/// IDs of the codecs that the fused scan reads.
pub mod ids {
    /// Frame of reference.
    pub const FOR: u8 = 2;
    /// Adaptive lossless decimal floats.
    pub const ALP: u8 = 3;
    /// Fast static symbol table for strings.
    pub const FSST: u8 = 4;
    /// Run-length encoding.
    pub const RLE: u8 = 5;
    /// One-bit-to-64-bit packing.
    pub const BITPACK: u8 = 1;
}

