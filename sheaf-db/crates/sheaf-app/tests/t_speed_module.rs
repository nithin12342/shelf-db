// Timestamp: 2026-12-22_14-49-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 8dd235a877948d67c167f0e955800f77f73dde9c
//
// t_speed_module.rs - the measured hardware floor and the theoretical scan speed.

#[path = "../src/bin/shelfdb_all/speed_cmd.rs"]
mod speed_cmd;

#[test]
fn speed_module_reports_a_passing_measured_floor() {
    let report = speed_cmd::run().expect("the speed measurements must run");
    println!("{report}");
    assert_eq!(report["status"], "PASS");
    assert!(report["copy_bandwidth_GBs"].as_f64().unwrap() > 0.0);
    assert!(report["file_read_bandwidth_GBs"].as_f64().unwrap() > 0.0);
    assert!(report["fsync_p50_ns"].as_u64().unwrap() > 0);
    assert!(report["floor_ns"].as_f64().unwrap() > 0.0);
    assert!(report["measured_ns"].as_u64().unwrap() > 0);
}
