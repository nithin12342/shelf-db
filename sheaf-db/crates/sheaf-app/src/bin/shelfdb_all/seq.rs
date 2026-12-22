// Timestamp: 2026-12-22_12-17-34 +05:30

use serde_json::{json, Value};
use sheaf_runtime::checklist::hardware_chain::{report_all, transfer_storage_to_ram};
use std::path::Path;

/// Move a real frozen CSV file through the sequential tier report.
pub fn run() -> Result<Value, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/verification_2026-12-21_08-48-39/data/payment_rows.csv");
    let transferred = transfer_storage_to_ram(&path)?;
    let reports = report_all(&path)?;
    let tiers: Vec<Value> = reports
        .iter()
        .map(|report| {
            json!({
                "tier": format!("{:?}", report.tier),
                "status": format!("{:?}", report.status),
                "bytes": report.bytes,
                "cause": report.cause
            })
        })
        .collect();
    Ok(json!({
        "tiers": tiers,
        "storage_to_ram_bytes": transferred.bytes
    }))
}
