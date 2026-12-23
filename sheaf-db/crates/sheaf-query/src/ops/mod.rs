// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// ops - pure kernels for the first-class topological TQL operators. Routing
// only: each kernel lives in its own leaf module and depends on the flat-table
// adapter. No kernel reads a file or calls a native backend.

pub mod analytics;
pub mod duckdb_grouping;
pub mod duckdb_reshape;
pub mod duckdb_window;
pub mod frontier_model;
pub mod glue;
pub mod join;
pub mod result;
pub mod table;
pub mod temporal;
pub mod tql_commands;
