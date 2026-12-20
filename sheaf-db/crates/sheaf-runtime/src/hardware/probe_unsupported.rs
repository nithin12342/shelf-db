// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/probe_unsupported.rs - explicit facts for an unsupported target (F15).

use super::capability::{Capability, HostFacts};

pub(super) fn probe() -> HostFacts {
    let reason = format!("hardware probe is not implemented for {}", std::env::consts::OS);
    let unsupported = Capability::Unsupported { reason: reason.clone() };
    HostFacts {
        platform: std::env::consts::OS.to_owned(),
        logical_cpus: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
        l1_cache_bytes: 0,
        l2_cache_bytes: 0,
        l3_cache_bytes: 0,
        dram_bytes: 0,
        nvme: unsupported.clone(),
        hdd: unsupported.clone(),
        rdma: unsupported.clone(),
        cuda: unsupported.clone(),
        io_uring: unsupported.clone(),
        huge_pages: unsupported,
    }
}
