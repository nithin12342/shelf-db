// Timestamp: 2026-12-22_15-20-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 4ed826346db22959411629674054f397bd877426
//
// Production test for the TQL file runner module. The inline program uses
// real rows from the frozen customer CSV fixture.

#[path = "../src/bin/shelfdb_all/tql_file_cmd.rs"]
mod tql_file_cmd;

use std::ffi::OsString;
use std::path::Path;

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

#[test]
fn inline_tql_program_runs_frozen_customer_rows() {
    let csv = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean/customer.csv");
    let text = std::fs::read_to_string(&csv).expect("frozen customer.csv is present");
    let mut program = String::from(
        "DEFINE CELL TYPE CustomerRow (dim: 0, discrete: { c_id: u64, c_name: string, c_segment: string, c_balance: f64 }, continuous: Float32[1]);\n\
         DEFINE HYPERCELL TYPE Customer (dim: 1, discrete: { }, continuous: Float32[1]);\n\
         DEFINE MORPHISM CustomerRowToCustomer: CustomerRow -> Customer USING PROJECTION { } AND MATRIX [[1.0]];\n",
    );
    for line in text.lines().filter(|line| !line.trim().is_empty()).take(3) {
        let row: Vec<&str> = line.split(',').map(str::trim).collect();
        assert_eq!(row.len(), 4, "frozen customer row has four fields");
        let id: u64 = row[0].parse().expect("customer id");
        let balance: f64 = row[3].parse().expect("customer balance");
        program.push_str(&format!(
            "INSERT CELL CustomerRow({}) DISCRETE {{ c_id: {id}, c_name: {}, c_segment: {}, c_balance: {} }} CONTINUOUS [{}];\n",
            1_000_000 + id,
            quote(row[1]),
            quote(row[2]),
            row[3],
            row[3]
        ));
        program.push_str(&format!(
            "INSERT HYPERCELL Customer({}) OVER BOUNDARY [CustomerRow({})] DISCRETE {{ }} CONTINUOUS [{}];\n",
            1_500_000 + id,
            1_000_000 + id,
            balance
        ));
    }
    program.push_str(
        "MATCH HYPERCELL h: Customer OVER (r: CustomerRow) \
         SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) \
         EMIT SECTION { r.c_id, r.c_name, r.c_segment, r.c_balance };\n",
    );

    let args = vec![OsString::from("tql"), OsString::from(&program)];
    let result = tql_file_cmd::run_from(&args).expect("production TQL execution passes");
    println!("OBSERVED_JSON {result}");
    assert_eq!(result["status"], "PASS");
    assert_eq!(result["source"], "inline");
    assert!(result.get("path").is_none());
    assert_eq!(result["bytes"], program.len());
    assert!(result["rows"].as_u64().unwrap_or(0) > 0);
    assert!(result["elapsed_ns"].as_u64().unwrap_or(0) > 0);
    assert!(result.get("first_row").is_some());
}
