// Tick hypercell aggregate tests.
// Timestamp: 2026-12-01_20-14-46 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
//
// Each test calls the production `topological::execute` path with a real TQL
// program. Expected values are derived here from the input rows.

use sheaf_app::model::Value;
use sheaf_app::topological::{execute, execute_bulk, execute_with, Limits};

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n";

/// Rows are (time, bucket, price, size). Cell id is 1000 + index.
fn tick_program(rows: &[(u64, u64, f64, u64)]) -> String {
    let mut source = String::from(DDL);
    for (index, (time, bucket, price, size)) in rows.iter().enumerate() {
        source.push_str(&format!(
            "INSERT HYPERCELL Tick({}) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: {time}, bucket: {bucket}, price: {price}, size: {size} }} CONTINUOUS [1.0, 0.0];\n",
            1000 + index
        ));
    }
    source
}

fn number(value: &Value) -> f64 {
    match value {
        Value::Int(v) => *v as f64,
        Value::Float(v) => *v,
        _ => panic!("a numeric value is required"),
    }
}

#[test]
fn grouped_aggregate_matches_window_arithmetic() {
    let rows = [
        (0, 0, 150.0, 100),
        (1, 0, 151.0, 101),
        (59, 0, 152.0, 102),
        (60, 1, 160.0, 200),
        (61, 1, 163.0, 201),
    ];
    let mut source = tick_program(&rows);
    source.push_str("MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, AVG(t.price), SUM(t.size) };");

    let output = execute(&source).expect("grouped tick query must execute");
    assert_eq!(output.columns, ["t.bucket", "AVG(t.price)", "SUM(t.size)"]);
    assert_eq!(output.rows.len(), 2, "two distinct minute buckets");

    // Bucket 0 holds the first three rows, bucket 1 holds the last two.
    let expected = [(0i64, (150.0 + 151.0 + 152.0) / 3.0, 100 + 101 + 102),
        (1, (160.0 + 163.0) / 2.0, 200 + 201)];
    for (row, (bucket, avg, sum)) in output.rows.iter().zip(expected) {
        assert_eq!(row[0], Value::Int(bucket));
        let Value::Float(actual) = row[1] else { panic!("AVG must be a float") };
        assert!((actual - avg).abs() < 1e-9, "bucket {bucket}: {actual} != {avg}");
        assert_eq!(row[2], Value::Int(sum));
    }
    assert_eq!(output.stats.candidate_rows, 5);
    assert!(output.plan.iter().any(|line| line.starts_with("Rust aggregate fold")));
}

#[test]
fn filtered_global_aggregate_matches_slice_arithmetic() {
    let rows = [
        (900, 15, 10.0, 1),
        (1500, 25, 20.0, 2),
        (4499, 74, 30.0, 3),
        (4500, 75, 999.0, 4),
    ];
    let mut source = tick_program(&rows);
    source.push_str("MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time >= 900 AND t.time < 4500 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { AVG(t.price), SUM(t.size), COUNT(t.size) };");

    let output = execute(&source).expect("slice aggregate must execute");
    assert_eq!(output.rows.len(), 1, "a global aggregate emits one row");
    let row = &output.rows[0];
    let Value::Float(avg) = row[0] else { panic!("AVG must be a float") };
    assert!((avg - 20.0).abs() < 1e-9, "expected (10+20+30)/3, got {avg}");
    assert_eq!(row[1], Value::Int(6));
    assert_eq!(row[2], Value::Int(3));
    assert_eq!(output.stats.candidate_rows, 3);
}

#[test]
fn last_and_max_use_scan_order() {
    let rows = [(5, 0, 11.0, 1), (7, 0, 9.0, 2), (9, 0, 13.0, 3)];
    let mut source = tick_program(&rows);
    source.push_str("MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { LAST(t.time), LAST(t.price), MAX(t.price), MIN(t.price) };");

    let output = execute(&source).expect("last aggregate must execute");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(number(&output.rows[0][0]), 9.0);
    assert_eq!(number(&output.rows[0][1]), 13.0);
    assert_eq!(number(&output.rows[0][2]), 13.0);
    assert_eq!(number(&output.rows[0][3]), 9.0);
}

#[test]
fn standard_limit_rejects_513_cells_and_bulk_limit_accepts_more() {
    let rows: Vec<(u64, u64, f64, u64)> = (0..600).map(|i| (i, i / 60, 100.0 + i as f64, i)).collect();
    let mut source = tick_program(&rows);
    source.push_str("MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.time };");

    let error = execute_with(&source, Limits { max_source: 1_000_000, max_tokens: 1_000_000, ..Limits::standard() })
        .expect_err("the untrusted cell limit must reject 601 cells");
    assert!(error.contains("cell limit of 512 exceeded"), "unexpected error: {error}");

    let output = execute_bulk(&source).expect("the bulk limit must accept 601 cells");
    assert_eq!(output.rows.len(), 600);
    assert_eq!(output.stats.scanned_rows, 600);
}

#[test]
fn aggregate_emit_without_group_key_is_rejected_by_the_validator() {
    let rows = [(0, 0, 1.0, 1)];
    let mut source = tick_program(&rows);
    source.push_str("MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.price, AVG(t.price) };");

    let error = execute(&source).expect_err("a non-grouped field must fail validation");
    assert!(error.contains("must be a group key"), "unexpected error: {error}");
}

#[test]
fn declared_limits_are_reported_and_standard_stays_small() {
    let standard = Limits::standard();
    let bulk = Limits::bulk();
    assert_eq!(standard.max_cells, 512);
    assert!(bulk.max_cells > standard.max_cells);
    assert!(bulk.max_source > standard.max_source);

    let rows = [(0, 0, 1.0, 1)];
    let mut source = tick_program(&rows);
    source.push_str("MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.time };");
    let output = execute_with(&source, standard).expect("one cell is inside the standard limit");
    assert_eq!(output.rows.len(), 1);
}
