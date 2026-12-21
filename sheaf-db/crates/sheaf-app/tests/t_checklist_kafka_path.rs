// Timestamp: 2026-12-21_11-07-34 +05:30
// Integration tests for the Apache Kafka sequential access checklist path.

use sheaf_app::checklist::kafka_path::{
    probe_kafka_sequential_access, ChecklistStatus,
};

#[test]
fn no_bootstrap_reports_blocked_with_named_cause() {
    let report = probe_kafka_sequential_access(None);

    assert_eq!(report.status, ChecklistStatus::Blocked);
    assert_eq!(
        report.cause.as_deref(),
        Some("no Apache Kafka broker configured")
    );
    assert_eq!(report.bytes_read, 0);
}

#[test]
fn dummy_bootstrap_reports_unreachable_cause() {
    let report = probe_kafka_sequential_access(Some("127.0.0.1:19092"));

    assert_eq!(report.status, ChecklistStatus::Blocked);
    assert_eq!(
        report.cause.as_deref(),
        Some("Apache Kafka broker is not reachable")
    );
    assert_eq!(report.bytes_read, 0);
}
