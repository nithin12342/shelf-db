// Timestamp: 2026-12-22_14-49-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 8dd235a877948d67c167f0e955800f77f73dde9c
//
// t_complexity_module - integration gate for the production complexity corpus.
// The corpus module builds every oracle from the frozen CSV rows and runs the
// real TQL executor. This test only checks the reported summary.

#[path = "../src/bin/shelfdb_all/complexity_cmd.rs"]
mod complexity_cmd;

#[test]
fn complexity_corpus_passes_every_oracle() {
    let report = complexity_cmd::run().expect("the complexity corpus must run");
    println!("complexity report: {report}");
    let operations = report["operations"].as_u64().expect("operations is a number");
    let verified = report["verified"].as_u64().expect("verified is a number");
    let ns_per_operation = report["ns_per_operation"].as_u64().expect("ns_per_operation is a number");
    let status = report["status"].as_str().expect("status is text");
    assert!(operations >= 220, "want at least 220 operations, got {operations}");
    assert_eq!(verified, operations, "every operation must match its oracle");
    assert_eq!(status, "PASS", "the corpus status must be PASS");
    assert!(ns_per_operation > 0, "the measured time per operation must be positive");
}
