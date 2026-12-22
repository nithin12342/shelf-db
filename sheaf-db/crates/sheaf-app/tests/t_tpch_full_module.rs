// Timestamp: 2026-12-22_15-59-46 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 41a2e990a23533fda105702e1ab4be13bafd73f3
//
// t_tpch_full_module.rs - integration test for the full TPC-H lineitem runner.
// The fixture is a real pipe-delimited TBL file with 12 rows. The oracle sum
// is derived from those exact rows, never hard-coded.

#[path = "../src/bin/shelfdb_all/tpch_full_cmd.rs"]
mod tpch_full_cmd;

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn full_tpch_runner_passes_a_real_twelve_row_tbl_fixture() {
    let pairs: Vec<(f64, f64)> = (0..12usize)
        .map(|i| (100.0 + (i as f64) * 13.25, ((i % 5) as f64) * 0.02))
        .collect();
    let oracle: f64 = pairs.iter().map(|(p, d)| p * (1.0 - d)).sum();
    let mut tbl = String::new();
    for (i, (price, discount)) in pairs.iter().enumerate() {
        tbl.push_str(&format!(
            "{}|{}|{}|{}|{:.2}|{:.2}|{:.2}|0.05|R|F|1996-03-13|1996-02-12|1996-03-22|DELIVER IN PERSON|TRUCK|fixture row {}|\n",
            i + 1,
            (i % 4) + 1,
            (i % 2) + 1,
            i + 1,
            1.0 + (i as f64),
            price,
            discount,
            i + 1
        ));
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before epoch")
        .as_nanos();
    let path: PathBuf = std::env::temp_dir().join(format!(
        "shelfdb_tpch_full_fixture_{}_{}.tbl",
        std::process::id(),
        nanos
    ));
    fs::write(&path, &tbl).expect("write 12-row TBL fixture");

    let args = vec![
        OsString::from("tpch-full"),
        OsString::from("--lineitem"),
        OsString::from(&path),
    ];
    let report = tpch_full_cmd::run_from(&args).expect("tpch-full run_from");
    println!("{}", report);

    assert_eq!(report["status"], "PASS");
    assert_eq!(report["rows"], 12);
    assert_eq!(report["expected_rows"], 12);
    assert_eq!(report["full_row_compatible"], true);
    assert_eq!(report["kernel_cells"], 12);
    assert!(report["load_ns"].as_u64().unwrap_or(0) > 0);
    assert!(report["sqlite_case_elapsed_ns"].as_u64().unwrap_or(0) > 0);
    assert!(report["duckdb_case_elapsed_ns"].as_u64().unwrap_or(0) > 0);
    assert!(report["postgres_case_elapsed_ns"].as_u64().unwrap_or(0) > 0);

    let tolerance = 1e-6 * 1.0_f64.max(oracle.abs());
    let reported_oracle = report["oracle_sum"].as_f64().expect("oracle_sum");
    let query_sum = report["query_sum"].as_f64().expect("query_sum");
    assert!(
        (reported_oracle - oracle).abs() <= tolerance,
        "independent oracle {} differs from fixture oracle {}",
        reported_oracle,
        oracle
    );
    assert!(
        (query_sum - oracle).abs() <= tolerance,
        "query sum {} differs from fixture oracle {}",
        query_sum,
        oracle
    );
    assert!(report["difference"].as_f64().unwrap_or(f64::INFINITY) <= tolerance);
    for key in [
        "sqlite_case_query_sum",
        "duckdb_case_query_sum",
        "postgres_case_query_sum",
    ] {
        let case_sum = report[key].as_f64().expect(key);
        assert!(
            (case_sum - oracle).abs() <= tolerance,
            "{} {} differs from fixture oracle {}",
            key,
            case_sum,
            oracle
        );
    }

    fs::remove_file(&path).expect("remove 12-row TBL fixture");
}
