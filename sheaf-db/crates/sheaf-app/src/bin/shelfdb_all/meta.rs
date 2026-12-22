// Timestamp: 2026-12-22_12-17-34 +05:30

use serde_json::{json, Value};
use sheaf_runtime::checklist::sequential_layout::{DenseMetadataIndex, SequentialArena, Tier};
use std::path::Path;

fn customer_rows() -> Result<Vec<Vec<String>>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean/customer.csv");
    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let rows: Vec<Vec<String>> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        .collect();
    if rows.is_empty() {
        return Err("customer fixture has no rows".into());
    }
    Ok(rows)
}

/// Build a real sequential arena and resolve every frozen key by direct slot.
pub fn run() -> Result<Value, String> {
    let rows = customer_rows()?;
    let mut arena = SequentialArena::new();
    for (index, row) in rows.iter().enumerate() {
        let payload = row.join(",");
        arena.insert((index + 1) as u64, Tier::Ram, 1, payload.as_bytes());
    }
    let index = DenseMetadataIndex::from_arena(&arena);
    let mut resolved = 0usize;
    for item in arena.metadata() {
        let ordered = arena.resolve(item.key).expect("ordered metadata resolve");
        let direct = index.resolve(item.key).expect("direct metadata resolve");
        if direct == &ordered && arena.read(item.key).is_some() {
            resolved += 1;
        }
    }
    Ok(json!({
        "rows": rows.len(),
        "slots": index.slot_count(),
        "resolved": resolved,
        "fallback_used": index.fallback_used()
    }))
}
