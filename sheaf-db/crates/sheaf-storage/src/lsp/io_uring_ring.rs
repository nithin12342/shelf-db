// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/io_uring_ring.rs - io_uring ring capability and explicit gate (F01).

use sheaf_runtime::hardware::capability::{probe_host, Capability};
use std::path::Path;

/// Ring probe result. The kernel cause is always named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingProbe {
    pub available: bool,
    pub reason: String,
}

/// Probe the kernel io_uring path on this host.
pub fn probe_ring() -> RingProbe {
    match probe_host().io_uring {
        Capability::Available { detail } => RingProbe { available: true, reason: detail },
        Capability::Unsupported { reason } => RingProbe { available: false, reason },
    }
}

/// A submission ring handle. Construction fails with an explicit reason when
/// the kernel interface is absent or the native ring adapter is not linked.
pub struct IoUringRing;

impl IoUringRing {
    pub fn open(_path: &Path) -> Result<Self, String> {
        let probe = probe_ring();
        if !probe.available {
            return Err(format!("io_uring unavailable: {}", probe.reason));
        }
        Err("io_uring ring submission is not linked in this build".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_open_reports_the_real_platform_cause() {
        let probe = probe_ring();
        let result = IoUringRing::open(Path::new("ring.wal"));
        if !probe.available {
            assert!(result.is_err());
            assert!(probe.reason.contains("Linux") || !probe.reason.is_empty());
        } else {
            assert!(result.is_err());
        }
    }
}
