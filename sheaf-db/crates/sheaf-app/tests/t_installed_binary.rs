// Timestamp: 2026-12-22_12-17-34 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: a0ab9928185ed31ce9034ae814c58ab5d87f323e
//
// Process level gates for the single installed ShelfDB binary.
// Each command runs in a separate operating system process.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn binary() -> PathBuf {
    std::env::var_os("SHELFDB_ALL_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/install/shelfdb_all.exe")
        })
}

fn run(command: &str) -> Value {
    let output = Command::new(binary())
        .arg(command)
        .output()
        .unwrap_or_else(|error| panic!("spawn {command}: {error}"));
    assert!(
        output.status.success(),
        "{command} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).expect("utf8 json");
    serde_json::from_str(text.trim()).expect("valid json from installed binary")
}

#[test]
fn installed_binary_has_no_fallback() {
    let value = run("native");
    assert_eq!(value["kernel_linked"], true);
    assert_eq!(value["storage_linked"], true);
    assert_eq!(value["wal_linked"], true);
    assert_eq!(value["spectral_source"], "cpp23");
    assert_eq!(value["fallback_activated"], false);
}

#[test]
fn installed_binary_resolves_metadata() {
    let value = run("meta");
    assert_eq!(value["rows"], 100);
    assert_eq!(value["slots"], 101);
    assert_eq!(value["resolved"], 100);
    assert_eq!(value["fallback_used"], false);
}

#[test]
fn installed_binary_moves_real_bytes() {
    let value = run("seq");
    assert_eq!(value["storage_to_ram_bytes"], 68874);
    assert_eq!(value["tiers"].as_array().expect("tier array").len(), 5);
}

#[test]
fn installed_binary_runs_distributed_primitives() {
    let value = run("dist");
    assert_eq!(value["quorum_intersects"], true);
    assert_eq!(value["hlc_monotonic"], true);
    assert_eq!(value["lww_tie_accepted"], true);
    assert_eq!(value["lww_winner"], "c");
    assert_eq!(value["two_phase_abort_has_no_partial_write"], true);
    assert_eq!(value["consistent_hash_moved_keys"], 270);
    assert_eq!(value["idempotent_replay"], true);
    assert_eq!(value["backpressure_without_drop"], true);
    assert_eq!(value["aggregate_matches"], true);
    assert_eq!(value["aggregate_rows"], 100);
    assert_eq!(value["aggregate_sum"], 470564.0);
    assert_eq!(value["gossip_dead_peer"], true);
}

#[test]
fn installed_binary_runs_pipeline() {
    let value = run("pipeline");
    assert_eq!(value["work_item_bytes"], 64);
    assert_eq!(value["work_item_alignment"], 64);
    assert_eq!(value["manifest_bytes"], 32);
    assert_eq!(value["arena_heap_growths"], 0);
    assert_eq!(value["equal_to_oracle"], true);
    assert_eq!(value["storage_reads"], 1);
    assert!(value["wal_commits"].as_u64().expect("wal commits") >= 1);
}

#[test]
fn installed_binary_runs_three_node_cluster() {
    let value = run("cluster");
    assert_eq!(value["nodes"], 3);
    assert_eq!(value["transport"], "tcp-loopback");
    assert_eq!(value["claims"], 2);
    assert_eq!(value["agreed_value"], 100);
}

#[test]
fn installed_binary_runs_sqlite_equivalence() {
    let value = run("sqlite");
    assert_eq!(value["cases"], 9);
    assert_eq!(value["engine"], "sqlite-in-process");
    assert_eq!(value["status"], "PASS");
}

#[test]
fn installed_binary_reports_linux_kernel_bypass_gate() {
    let value = run("io_uring");
    assert_eq!(value["platform"], "windows");
    assert_eq!(value["available"], false);
    assert_eq!(value["reason"], "not Linux");
    assert_eq!(value["open_error"], "io_uring unavailable: not Linux");
}

#[test]
fn installed_binary_verifies_complexity_corpus() {
    let value = run("complexity");
    assert_eq!(value["status"], "PASS");
    assert!(value["operations"].as_u64().expect("operations") >= 220);
    assert_eq!(value["operations"], value["verified"]);
    assert!(value["ns_per_operation"].as_f64().expect("ns per operation") > 0.0);
}

#[test]
fn installed_binary_reports_hardware_floors() {
    let value = run("speed");
    assert_eq!(value["status"], "PASS");
    assert_eq!(value["query_matches_csv"], true);
    assert!(value["copy_bandwidth_GBs"].as_f64().expect("copy bandwidth") > 0.0);
    assert!(value["file_read_bandwidth_GBs"].as_f64().expect("read bandwidth") > 0.0);
    assert!(value["fsync_p50_ns"].as_u64().expect("fsync p50") > 0);
    assert!(value["floor_ns"].as_f64().expect("floor ns") > 0.0);
    assert!(value["measured_ns"].as_u64().expect("measured ns") > 0);
}
