// Timestamp: 2026-12-21_08-54-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_import_schema_gate.rs - Phase 1 gate for the data import verification plan.
// Parses both production TQL schemas with the real lexer and parser, then runs
// a real three-face hypercell query over Dataset B through execute_bulk.

use sheaf_app::model::Value;
use sheaf_app::topological;
use sheaf_query::syntax::ast::Stmt;
use sheaf_query::syntax::parser::parse_program;
use std::path::{Path, PathBuf};

fn verification_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../results/verification_2026-12-21_08-48-39")
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn read_rows(path: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        .collect()
}

fn schema(name: &str) -> String {
    let path = verification_dir().join("schemas").join(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

#[test]
fn phase1_production_parser_accepts_both_schemas() {
    let trade = parse_program(&schema("trade_schema.tql"))
        .expect("production TQL parser must accept the trade schema");
    let cells = trade.stmts.iter().filter(|s| matches!(s, Stmt::DefineCell(_))).count();
    let hypers = trade.stmts.iter().filter(|s| matches!(s, Stmt::DefineCell(d) if d.dim > 0)).count();
    let morphs = trade.stmts.iter().filter(|s| matches!(s, Stmt::DefineMorphism(_))).count();
    assert_eq!((cells, hypers, morphs), (6, 3, 3));

    let payment = parse_program(&schema("payment_schema.tql"))
        .expect("production TQL parser must accept the payment schema");
    let cells = payment.stmts.iter().filter(|s| matches!(s, Stmt::DefineCell(d) if d.dim == 0)).count();
    let hypers = payment.stmts.iter().filter(|s| matches!(s, Stmt::DefineCell(d) if d.dim > 0)).count();
    let morphs = payment.stmts.iter().filter(|s| matches!(s, Stmt::DefineMorphism(_))).count();
    assert_eq!((cells, hypers, morphs), (3, 1, 3));
}

fn payment_program() -> String {
    let data = verification_dir().join("data");
    let accounts = read_rows(&data.join("payment_accounts.csv"));
    let merchants = read_rows(&data.join("payment_merchants.csv"));
    let countries = read_rows(&data.join("payment_countries.csv"));
    let payments = read_rows(&data.join("payment_rows.csv"));

    let mut source = schema("payment_schema.tql");
    for row in &accounts {
        let id: u64 = row[0].parse().expect("account id");
        source.push_str(&format!(
            "INSERT CELL Account({}) DISCRETE {{ account_id: {id}, owner: {}, country_code: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            10_000_000 + id, quote(&row[1]), quote(&row[2])
        ));
    }
    for row in &merchants {
        let id: u64 = row[0].parse().expect("merchant id");
        source.push_str(&format!(
            "INSERT CELL Merchant({}) DISCRETE {{ merchant_id: {id}, category: {}, risk_tier: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            20_000_000 + id, quote(&row[1]), row[2]
        ));
    }
    for row in &countries {
        let id: u64 = row[0].parse().expect("country id");
        source.push_str(&format!(
            "INSERT CELL Country({}) DISCRETE {{ country_id: {id}, code: {}, region: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            30_000_000 + id, quote(&row[1]), quote(&row[2])
        ));
    }
    for row in &payments {
        let id: u64 = row[0].parse().expect("payment id");
        let account: u64 = row[1].parse().expect("payment account");
        let merchant: u64 = row[2].parse().expect("payment merchant");
        let country: u64 = row[3].parse().expect("payment country");
        let memo = if row[7].is_empty() { String::new() } else { format!(", memo: {}", quote(&row[7])) };
        source.push_str(&format!(
            "INSERT HYPERCELL Payment({}) OVER BOUNDARY [Account({}), Merchant({}), Country({})] DISCRETE {{ tx_id: {id}, amount: {}, risk: {}, currency: {}{memo} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            40_000_000 + id, 10_000_000 + account, 20_000_000 + merchant, 30_000_000 + country,
            row[4], row[5], quote(&row[6])
        ));
    }
    source
}

fn integer(value: &Value) -> i64 {
    match value {
        Value::Int(v) => *v,
        other => panic!("an integer value is required, found {other:?}"),
    }
}

#[test]
fn phase1_three_face_payment_query_matches_fixture_rows() {
    let data = verification_dir().join("data");
    let payments = read_rows(&data.join("payment_rows.csv"));
    let mut program = payment_program();
    program.push_str(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) \
         SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) \
         EMIT SECTION { p.tx_id, p.amount, a.account_id, m.merchant_id, c.country_id } \
         ORDER BY p.tx_id LIMIT 5;\n",
    );
    let output = topological::execute_bulk(&program).expect("three-face query must execute");
    assert_eq!(output.rows.len(), 5);
    for (row, source_row) in output.rows.iter().zip(payments.iter()) {
        assert_eq!(integer(&row[0]), source_row[0].parse::<i64>().expect("tx id"));
        assert_eq!(integer(&row[2]), source_row[1].parse::<i64>().expect("account id"));
        assert_eq!(integer(&row[3]), source_row[2].parse::<i64>().expect("merchant id"));
        assert_eq!(integer(&row[4]), source_row[3].parse::<i64>().expect("country id"));
    }
}
