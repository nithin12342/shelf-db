// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/wal_backend.rs - WAL backend selection with an explicit fallback report (F01, F02).

use super::wal::{self, WalWriter};
use sheaf_runtime::hardware::capability::{probe_host, Capability};
use std::path::Path;

/// Which backend serves the durable append path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendKind {
    PortableWal,
    IoUring,
}

/// Reported selection facts. A fallback is never silent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendReport {
    pub kind: BackendKind,
    pub fallback_used: bool,
    pub fallback_reason: Option<String>,
    pub platform_io_uring: Capability,
}

/// One open WAL writer with its backend report.
pub struct WalBackend {
    writer: WalWriter,
    report: BackendReport,
}

impl WalBackend {
    /// Open the WAL path. The portable WAL is used when io_uring is absent,
    /// and the report names that cause.
    pub fn open(path: &Path) -> std::io::Result<Self> {
        let platform = probe_host().io_uring;
        let (kind, fallback_used, fallback_reason) = match &platform {
            Capability::Unsupported { reason } => (
                BackendKind::PortableWal,
                true,
                Some(format!("io_uring unavailable: {reason}")),
            ),
            Capability::Available { .. } => (
                BackendKind::PortableWal,
                true,
                Some("io_uring ring submission is not linked in this build".into()),
            ),
        };
        let writer = WalWriter::create(path)?;
        Ok(Self {
            writer,
            report: BackendReport { kind, fallback_used, fallback_reason, platform_io_uring: platform },
        })
    }

    pub fn append(&mut self, payload: &[u8]) -> std::io::Result<()> {
        self.writer.append(payload)
    }

    pub fn flush(&mut self) -> std::io::Result<()> {
        self.writer.flush()
    }

    pub fn report(&self) -> &BackendReport {
        &self.report
    }

    pub fn replay(path: &Path) -> std::io::Result<(Vec<Vec<u8>>, bool)> {
        wal::replay(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_reports_fallback_on_this_host() {
        let dir = std::env::temp_dir().join("sheaf_wal_backend_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("backend.wal");
        let mut backend = WalBackend::open(&path).expect("open");
        backend.append(b"one").expect("append");
        backend.flush().expect("flush");
        let report = backend.report().clone();
        if !report.platform_io_uring.is_available() {
            assert!(report.fallback_used);
            assert!(report.fallback_reason.is_some());
        }
        drop(backend);
        let (records, torn) = WalBackend::replay(&path).expect("replay");
        assert_eq!(records, vec![b"one".to_vec()]);
        assert!(!torn);
        let _ = std::fs::remove_file(&path);
    }
}
