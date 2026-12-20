// Timestamp: 2026-12-20_20-31-53 +05:30
// crates/sheaf-storage/src/lsp/io_uring_wal.rs — io_uring WAL capability gate (F01).
//
// The ring submission adapter is selected through the hardware capability
// probe. A host without io_uring returns Unsupported with the named cause.
// The portable WAL path is reported by wal_backend.rs when it is used.

use sheaf_runtime::hardware::capability::{probe_host, Capability};

pub struct IoUringWal;

impl IoUringWal {
    /// The kernel capability for this host.
    pub fn capability() -> Capability {
        probe_host().io_uring
    }

    pub fn create(_path: &std::path::Path) -> std::io::Result<Self> {
        match Self::capability() {
            Capability::Unsupported { reason } => Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                format!("io_uring is not available on this platform: {reason}"),
            )),
            Capability::Available { .. } => Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "io_uring ring submission is not linked in this build",
            )),
        }
    }
}
