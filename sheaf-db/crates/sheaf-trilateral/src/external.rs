//! external - reads the external side from current-cycle result files.
//! Timestamp: 2026-11-29_17-12-16 +05:30.

use crate::queries::legacy_id;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// One external result row.
pub struct ExternalRow {
    pub query: String,
    pub engine: String,
    pub opponent_us: f64,
    pub shelfb_us: f64,
    pub checksum_match: Option<bool>,
    pub note: String,
}

fn read(path: &Path) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()))
}

/// Four relational opponents with one measurement shape.
fn relational(results: &Path, file: &str, key: &str, engine: &str, out: &mut Vec<ExternalRow>) {
    let doc = read(&results.join(file));
    let Some(measurements) = doc["measurements"].as_array() else { return };
    for measurement in measurements {
        let Some(source_id) = measurement["id"].as_str() else { continue };
        let Some(opponent) = measurement[key].as_f64() else { continue };
        let Some(shelfb) = measurement["shelf_us"].as_f64() else { continue };
        for qid in ["A-Q01", "A-Q03", "A-Q09", "A-Q10"] {
            if legacy_id(qid) != source_id {
                continue;
            }
            out.push(ExternalRow {
                query: qid.to_string(),
                engine: engine.to_string(),
                opponent_us: opponent,
                shelfb_us: shelfb,
                checksum_match: measurement["checksum_match"].as_bool(),
                note: "opponent time includes process startup".to_string(),
            });
        }
    }
}

/// MongoDB uses millisecond medians and a parity array.
fn mongo(results: &Path, out: &mut Vec<ExternalRow>) {
    let doc = read(&results.join("benchmark_cycle_2026-11-29_09-33-38/result_2026-11-29_09-33-38.json"));
    let Some(parity) = doc["parity"].as_array() else { return };
    for qid in ["A-Q01", "A-Q03", "A-Q09", "A-Q10"] {
        let source = legacy_id(qid);
        let ms = doc["query_time_ms_median"][source].as_f64();
        let shelf = doc["shelfb_elapsed_us"][source].as_f64();
        let (Some(ms), Some(shelf)) = (ms, shelf) else { continue };
        let matched = parity
            .iter()
            .find(|p| p["id"].as_str() == Some(source))
            .and_then(|p| p["checksum_match"].as_bool());
        out.push(ExternalRow {
            query: qid.to_string(),
            engine: "MongoDB".to_string(),
            opponent_us: ms * 1000.0,
            shelfb_us: shelf,
            checksum_match: matched,
            note: "mongosh process startup included in opponent time".to_string(),
        });
    }
}

/// Assemble every external row.
pub fn collect(results: &Path) -> Vec<ExternalRow> {
    let mut out = Vec::new();
    relational(
        results,
        "benchmark_cycle_2026-11-28_15-50-30/result_2026-11-28_15-50-30.json",
        "sqlite_us_per_query",
        "SQLite",
        &mut out,
    );
    relational(
        results,
        "benchmark_cycle_2026-11-28_16-07-01/result_2026-11-28_16-07-01.json",
        "duckdb_us_per_query",
        "DuckDB",
        &mut out,
    );
    relational(
        results,
        "benchmark_cycle_2026-11-28_19-41-00/result_2026-11-28_19-41-00.json",
        "postgres_us_per_query",
        "PostgreSQL",
        &mut out,
    );
    relational(
        results,
        "benchmark_cycle_2026-11-28_19-52-05/result_2026-11-28_19-52-05.json",
        "mariadb_us_per_query",
        "MariaDB",
        &mut out,
    );
    mongo(results, &mut out);
    out.sort_by(|a, b| a.query.cmp(&b.query).then(a.engine.cmp(&b.engine)));
    out
}

/// Convert one row into a JSON value for the evidence file.
pub fn to_json(row: &ExternalRow) -> Value {
    json!({
        "query": row.query,
        "side": row.engine,
        "mode": "current benchmark cycle",
        "elapsed_us": row.opponent_us,
        "shelfb_elapsed_us": row.shelfb_us,
        "checksum_match": row.checksum_match,
        "note": row.note,
    })
}
