// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D3. Zero-copy codec fusion for scans.
//
// The five codecs keep their existing encode path. This module adds one scan
// path that reads those wire formats one value at a time. The scanner owns no
// value buffer. It borrows the encoded bytes and decodes into a stack slot, or
// into scratch that the caller supplies. A scan of a million values allocates
// no decompression buffer.
//
// Traceability: REQ-D3 -> SPEC-D3 -> FILE-D3 -> FUSED_SCAN -> VERIFY-D3.

// Split into one router, one error module, one scanner, and one test module.

mod errors;
mod scan;

#[cfg(test)]
mod tests;

pub use self::errors::{ids, FusedError};
pub use self::scan::FusedScan;
