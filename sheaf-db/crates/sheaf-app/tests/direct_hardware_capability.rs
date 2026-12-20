// Timestamp: 2026-12-20_21-40-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// direct_hardware_capability.rs - DC-01 HT-01.
// Calls probe_host() on the real host and compares the measured facts with
// the stated host expectation.

use sheaf_runtime::hardware::capability::{probe_host, Capability};

#[test]
fn dc01_probe_host_reports_measured_l2_l3_and_named_absences() {
    let facts = probe_host();
    assert_eq!(facts.l2_cache_bytes, 2_097_152);
    assert_eq!(facts.l3_cache_bytes, 4_194_304);
    assert!(facts.nvme.is_available(), "NVMe must be available: {:?}", facts.nvme);
    assert_eq!(
        facts.hdd,
        Capability::Unsupported { reason: "no HDD present".into() }
    );
    assert_eq!(
        facts.rdma,
        Capability::Unsupported { reason: "no RDMA device".into() }
    );
    assert_eq!(
        facts.cuda,
        Capability::Unsupported { reason: "no CUDA device".into() }
    );
    assert_eq!(
        facts.io_uring,
        Capability::Unsupported { reason: "not Linux".into() }
    );
}
