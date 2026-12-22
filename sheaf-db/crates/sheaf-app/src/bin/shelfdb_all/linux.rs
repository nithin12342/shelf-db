// Timestamp: 2026-12-22_12-48-43 +05:30
// Linux kernel bypass probe exposed by the installed binary.

use serde_json::{json, Value};
use sheaf_storage::lsp::io_uring_ring::{probe_ring, IoUringRing};
use std::path::Path;

/// Report the real Linux io_uring capability and ring open result.
pub fn run() -> Result<Value, String> {
    let probe = probe_ring();
    let path = Path::new("/tmp/sheaf_all_ring.wal");
    let open_error = IoUringRing::open(path).err();
    Ok(json!({
        "platform": std::env::consts::OS,
        "available": probe.available,
        "reason": probe.reason,
        "open_error": open_error
    }))
}
