// Timestamp: 2026-12-06_17-52-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9d3b87e3d87c46d9f7e50847504037e1e287fe59
//
// exec - post-scan operators for the Topological Query Language (TQL)
// executor. Each operator reads the finished QueryOutput. No operator changes
// the typed local scan or the BCSF 16-byte slab.

pub mod acc;
pub mod agg_bucket;
pub mod cardinality;
pub mod collection_ops;
pub mod compose;
pub mod continuous;
pub mod expr_map;
pub mod facet;
pub mod fold;
pub mod frontier;
pub mod frontier_algorithm;
pub mod graph_algo;
pub mod incidence_csr;
pub mod mutation;
pub mod order_by;
pub mod partition_clause;
pub mod path_search;
pub mod projection;
pub mod radix;
pub mod regex_bounded;
pub mod reshape;
pub mod sequence;
pub mod sieve;
pub mod similarity;
pub mod sketch;
pub mod string_pred;
pub mod temporal;
pub mod text_search;
pub mod time_bucket;
pub mod traverse;
pub mod version_query;
pub mod window;
pub mod window_stride;
