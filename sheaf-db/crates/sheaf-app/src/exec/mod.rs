// Timestamp: 2026-12-06_17-52-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9d3b87e3d87c46d9f7e50847504037e1e287fe59
//
// exec - post-scan operators for the Topological Query Language (TQL)
// executor. Each operator reads the finished QueryOutput. No operator changes
// the typed local scan or the BCSF 16-byte slab.

pub mod acc;
pub mod cardinality;
pub mod expr_map;
pub mod fold;
pub mod frontier;
pub mod frontier_algorithm;
pub mod incidence_csr;
pub mod order_by;
pub mod radix;
pub mod sieve;
pub mod string_pred;
pub mod window_stride;
