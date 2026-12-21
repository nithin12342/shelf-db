// Timestamp: 2026-12-21_11-07-34 +05:30
// Distributed checklist test for the multi-host gate and loopback proof.

use sheaf_engine::checklist::distributed::*;

#[test]
fn multi_host_is_blocked_and_loopback_is_separate() {
    std::env::remove_var("SHEAF_MULTI_HOST_PEERS");
    let multi = report_multi_host();
    assert_eq!(multi.status, ClusterStatus::Blocked);
    assert_eq!(multi.cause, Some(NO_CLUSTER));

    let loopback = report_loopback_replication();
    assert_eq!(loopback.status, ClusterStatus::Pass);
    assert_eq!(loopback.cause, None);
}
