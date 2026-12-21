// Timestamp: 2026-12-21_09-16-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_ops_matrix_limits.rs - Phase 3 Dataset D standard and bulk limit cases.
// The 512/513 boundaries and the 10,000-row bulk import run on real rows.

mod common;

use common::*;
use serde_json::Value as Json;
use sheaf_app::model::Value;
use sheaf_app::topological;
fn bulk_query(emit: &str) -> String {
    format!(
        "MATCH HYPERCELL b: Bulk OVER (r: BulkRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ {emit} }};\n"
    )
}

#[test]
fn standard_limit_accepts_exactly_512_cells() {
    let source = bulk_program(256) + &bulk_query("r.b_id");
    let output = topological::execute(&source).expect("512 cells must pass the standard limit");
    assert_eq!(output.rows.len(), 256);
    let rows = read_rows(&data_dir().join("bulk_lineitem.csv"));
    for (got, src) in output.rows.iter().zip(rows.iter().take(256)) {
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
    }
}

#[test]
fn standard_limit_rejects_the_513th_cell_with_named_error() {
    let rows = read_rows(&data_dir().join("bulk_lineitem.csv"));
    let src = &rows[256];
    let extra = format!(
        "INSERT CELL BulkRow({}) DISCRETE {{ b_id: {}, b_order: {}, b_part: {}, b_quantity: {}, b_price: {}, b_return: {} }} CONTINUOUS [{}];\n",
        1_000_000 + src[0].parse::<u64>().unwrap(),
        src[0], src[1], src[2], src[3], src[4], quote(&src[5]), src[4]
    );
    let source = bulk_program(256) + &extra + &bulk_query("r.b_id");
    let error = topological::execute(&source).expect_err("513 cells must fail the standard limit");
    assert!(error.contains("cell limit of 512 exceeded"), "{error}");
}

#[test]
fn bulk_limit_accepts_513_rows_and_returns_their_sum() {
    let rows = read_rows(&data_dir().join("bulk_lineitem.csv"));
    let source = bulk_program(513) + &bulk_query("COUNT(r.b_id), SUM(r.b_price)");
    let output = topological::execute_bulk(&source).expect("bulk path must accept 513 rows");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(int(&output.rows[0][0]), 513);
    let want: f64 = rows
        .iter()
        .take(513)
        .map(|row| row[4].parse::<f64>().unwrap())
        .sum();
    assert!((float(&output.rows[0][1]) - want).abs() < 1e-4);
}

#[test]
fn bulk_path_imports_all_10000_dataset_d_rows_and_matches_frozen_sums() {
    let frozen: Json = expected();
    let want = &frozen["expected"]["dataset_d"];
    let source =
        bulk_program(10_000) + &bulk_query("COUNT(r.b_id), SUM(r.b_price), SUM(r.b_quantity), MAX(r.b_id)");
    let output = topological::execute_bulk(&source).expect("bulk 10,000-row import must run");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(int(&output.rows[0][0]), want["count"].as_i64().unwrap());
    assert!((float(&output.rows[0][1]) - want["bulk_price_sum"].as_f64().unwrap()).abs() < 1e-2);
    assert!(
        (float(&output.rows[0][2]) - want["bulk_quantity_sum"].as_f64().unwrap()).abs() < 1e-2
    );
    assert_eq!(int(&output.rows[0][3]), 10_000);
    let oracle_sum: f64 = read_rows(&data_dir().join("bulk_lineitem.csv"))
        .iter()
        .map(|row| row[4].parse::<f64>().unwrap())
        .sum();
    assert!((oracle_sum - want["bulk_price_sum"].as_f64().unwrap()).abs() < 1e-6);
}
