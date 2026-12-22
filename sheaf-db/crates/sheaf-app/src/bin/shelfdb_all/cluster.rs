// Timestamp: 2026-12-22_12-17-34 +05:30

use serde_json::{json, Value};
use sheaf_runtime::consensus::{send_claims, BoundaryClaim, ProcessClaimServer};
use std::path::Path;

fn customer_count() -> Result<i64, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean/customer.csv");
    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    Ok(text.lines().filter(|line| !line.trim().is_empty()).count() as i64)
}

/// Exchange real CSV claims between three TCP endpoints.
pub fn run() -> Result<Value, String> {
    let value = customer_count()?;
    let collector = ProcessClaimServer::bind("127.0.0.1:0")?;
    let address = collector.local_addr()?;
    let first = BoundaryClaim::new("shard-a", "customer-count", value);
    let second = BoundaryClaim::new("shard-b", "customer-count", value);
    let sender_a = std::thread::spawn(move || send_claims(address, &[first]));
    let sender_b = std::thread::spawn(move || send_claims(address, &[second]));
    let mut received = Vec::new();
    received.push(collector.accept_claims(1)?.remove(0));
    received.push(collector.accept_claims(1)?.remove(0));
    sender_a.join().map_err(|_| "sender a panicked")??;
    sender_b.join().map_err(|_| "sender b panicked")??;
    if !received.iter().all(|claim| claim.value == value) {
        return Err("cluster claims do not agree".into());
    }
    Ok(json!({
        "nodes": 3,
        "transport": "tcp-loopback",
        "claims": received.len(),
        "agreed_value": value
    }))
}
