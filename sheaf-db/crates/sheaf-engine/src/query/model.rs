// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/model.rs - neutral query result types for the engine bridge (F05).
//
// The engine crate cannot depend on sheaf-app because sheaf-app depends on
// sheaf-engine. These types mirror the production QueryOutput shape. The app
// converts between its model and these types at the bridge boundary.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EngineValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
}

pub type EngineRow = Vec<EngineValue>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionStats {
    pub scanned_rows: usize,
    pub candidate_rows: usize,
    pub output_rows: usize,
    pub elapsed_us: u128,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QueryOutput {
    pub columns: Vec<String>,
    pub rows: Vec<EngineRow>,
    pub affected: usize,
    pub tql: Option<String>,
    pub plan: Vec<String>,
    pub stats: ExecutionStats,
}

/// The real persisted dataset a placed or sharded query reads.
///
/// `program` holds the TQL definitions and insert statements for the dataset.
/// `segment_path` holds the same cells in a durable BCSF segment. The engine
/// opens the segment to measure bytes, partition cells, and place work on the
/// probed tiers before it hands the TQL text to the local executor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryDataset {
    pub program: String,
    pub segment_path: PathBuf,
    pub partition_target_bytes: usize,
}

impl QueryDataset {
    pub fn new(program: impl Into<String>, segment_path: impl Into<PathBuf>, partition_target_bytes: usize) -> Self {
        Self {
            program: program.into(),
            segment_path: segment_path.into(),
            partition_target_bytes: partition_target_bytes.max(1),
        }
    }

    /// The complete TQL program: dataset definitions and inserts, then the query.
    pub fn full_source(&self, query: &str) -> String {
        format!("{}{}", self.program, query)
    }
}
