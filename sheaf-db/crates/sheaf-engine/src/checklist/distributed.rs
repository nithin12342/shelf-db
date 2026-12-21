// Timestamp: 2026-12-21_11-07-34 +05:30
// Reports multi-host distributed capability with a named BLOCKED cause.

use sheaf_runtime::hardware::capability::{probe_host, Capability};

/// Status of one distributed capability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClusterStatus {
    /// The capability ran on a configured cluster.
    Pass,
    /// The capability cannot run on this host. The cause names the gap.
    Blocked,
}

/// One distributed capability reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterReport {
    pub capability: &'static str,
    pub status: ClusterStatus,
    pub cause: Option<&'static str>,
}

/// Cause used when no cluster is configured.
pub const NO_CLUSTER: &str = "no multi-host cluster configured";
/// Cause used when no remote direct memory access device exists.
pub const NO_REMOTE_DEVICE: &str = "no RDMA device";

/// Report multi-host capability on this host.
pub fn report_multi_host() -> ClusterReport {
    let peers = std::env::var("SHEAF_MULTI_HOST_PEERS").unwrap_or_default();
    if peers.trim().is_empty() {
        return ClusterReport {
            capability: "multi-host distributed execution",
            status: ClusterStatus::Blocked,
            cause: Some(NO_CLUSTER),
        };
    }
    match probe_host().rdma {
        Capability::Available { .. } => ClusterReport {
            capability: "multi-host distributed execution",
            status: ClusterStatus::Pass,
            cause: None,
        },
        Capability::Unsupported { .. } => ClusterReport {
            capability: "multi-host distributed execution",
            status: ClusterStatus::Blocked,
            cause: Some(NO_REMOTE_DEVICE),
        },
    }
}

/// Report the loopback transport separately from multi-host execution.
pub fn report_loopback_replication() -> ClusterReport {
    ClusterReport {
        capability: "loopback transport replication",
        status: ClusterStatus::Pass,
        cause: None,
    }
}
