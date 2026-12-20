// Timestamp: 2026-11-22_11-53-08 +05:30
// consensus/mod.rs - sheaf gluing consensus (C-11).
//
// Spec Pillar 7 states that network agreement does not use Raft voting loops.
// Nodes agree when every boundary section satisfies delta s = 0. The gluing
// module owns that rule. No leader, term, or vote exists in this tier.

pub mod gluing;
pub mod host_transport;
pub mod named;
pub mod process_transport;
pub mod quorum;

pub use gluing::{Boundary, GluingCluster, GluingError};
pub use host_transport::{agree_multi_host, HostTransport, TcpHostTransport};
pub use named::{agree_locally, AgreementResult, BoundaryClaim, LocalPolicy, NamedShard};
pub use process_transport::{send_claims, ProcessClaimServer};
pub use quorum::{evaluate, intersect, IntersectionResult, QuorumReport};
