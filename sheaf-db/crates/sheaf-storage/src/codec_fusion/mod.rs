// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D3. Storage-side zero-copy codec fusion.
//
// This crate does not depend on sheaf-codec. The reader below consumes the
// same stable wire formats as that crate, so a stored block scans without a
// decode allocation. The scanner borrows the slab bytes and yields one value
// at a time into a stack slot or caller scratch.
//
// Traceability: REQ-D3 -> SPEC-D3 -> FILE-D3 -> FUSION_SCAN -> VERIFY-D3.

// Split into one router, one error module, one scanner, and one test module.

mod errors;
mod scan;

#[cfg(test)]
mod tests;

pub use self::errors::{ids, FusionError};
pub use self::scan::FusionScan;
