// Timestamp: 2026-12-22_12-17-34 +05:30

use serde_json::{json, Value};
use sheaf_native::{math::spectral_interval, native_kernel_linked, native_storage_linked, native_wal_linked};

/// Report the linked native tiers and the source of one real math result.
pub fn run() -> Result<Value, String> {
    let interval = spectral_interval(1.0, 2.0).map_err(|error| error.to_string())?;
    Ok(json!({
        "kernel_linked": native_kernel_linked(),
        "storage_linked": native_storage_linked(),
        "wal_linked": native_wal_linked(),
        "spectral_source": interval.source,
        "fallback_activated": interval.source != "cpp23"
    }))
}
