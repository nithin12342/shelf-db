// Timestamp: 2026-12-21_09-16-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_ops_matrix_schema_insert.rs - Phase 3 cases for DEFINE and INSERT on the
// imported fixtures. Expected values come from the fixture CSV rows or from
// the declared schema text. No expected value is a production constant.

mod common;

use common::*;
use sheaf_query::syntax::ast::Stmt;
use sheaf_query::syntax::parser::parse_program;
use std::collections::BTreeMap;

fn cell_defs(schema_text: &str) -> (BTreeMap<String, (u8, Vec<String>, usize)>, usize) {
    let program = parse_program(schema_text).expect("schema parses");
    let mut cells = BTreeMap::new();
    let mut morphs = 0usize;
    for stmt in program.stmts {
        match stmt {
            Stmt::DefineCell(d) => {
                cells.insert(d.name, (d.dim, d.discrete_fields, d.cont_dim));
            }
            Stmt::DefineMorphism(_) => morphs += 1,
            _ => panic!("schema holds a non-definition statement"),
        }
    }
    (cells, morphs)
}

#[test]
fn ddl_trade_schema_has_exact_types_fields_and_morphisms() {
    let (cells, morphs) = cell_defs(&schema("trade_schema.tql"));
    assert_eq!(cells.len(), 6);
    assert_eq!(morphs, 3);
    let row = ["c_id", "c_name", "c_segment", "c_balance"];
    assert_eq!(cells["CustomerRow"], (0, row.iter().map(|s| s.to_string()).collect(), 1));
    let order = ["o_id", "o_customer", "o_status", "o_total"];
    assert_eq!(cells["OrderRow"], (0, order.iter().map(|s| s.to_string()).collect(), 1));
    let line = ["l_id", "l_order", "l_part", "l_quantity", "l_price", "l_return"];
    assert_eq!(cells["LineItemRow"], (0, line.iter().map(|s| s.to_string()).collect(), 1));
    for name in ["Customer", "Order", "LineItem"] {
        assert_eq!(cells[name], (1, Vec::new(), 1), "{name}");
    }
}

#[test]
fn ddl_payment_schema_has_exact_types_fields_and_morphisms() {
    let (cells, morphs) = cell_defs(&schema("payment_schema.tql"));
    assert_eq!(cells.len(), 4);
    assert_eq!(morphs, 3);
    let account = ["account_id", "owner", "country_code"];
    assert_eq!(cells["Account"], (0, account.iter().map(|s| s.to_string()).collect(), 4));
    let merchant = ["merchant_id", "category", "risk_tier"];
    assert_eq!(cells["Merchant"], (0, merchant.iter().map(|s| s.to_string()).collect(), 4));
    let country = ["country_id", "code", "region"];
    assert_eq!(cells["Country"], (0, country.iter().map(|s| s.to_string()).collect(), 4));
    let payment = ["tx_id", "amount", "risk", "currency", "memo"];
    assert_eq!(cells["Payment"], (2, payment.iter().map(|s| s.to_string()).collect(), 4));
}

#[test]
fn ddl_invalid_discrete_type_returns_named_error() {
    let source = "DEFINE CELL TYPE Bad (dim: 0, discrete: { x: decimal }, continuous: Float32[1]);\n\
MATCH HYPERCELL h: Bad OVER (r: Bad) SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 1.0) EMIT SECTION { r.x };\n";
    let error = sheaf_app::topological::execute_bulk(source).expect_err("decimal type must fail");
    assert!(error.contains("unsupported discrete type decimal"), "{error}");
}

#[test]
fn ddl_duplicate_field_returns_named_error() {
    let source = "DEFINE CELL TYPE Bad (dim: 0, discrete: { x: u64, x: string }, continuous: Float32[1]);\n\
MATCH HYPERCELL h: Bad OVER (r: Bad) SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 1.0) EMIT SECTION { r.x };\n";
    let error = sheaf_app::topological::execute_bulk(source).expect_err("duplicate field must fail");
    assert!(error.contains("duplicate field Bad.x"), "{error}");
}

#[test]
fn ddl_bad_dimension_returns_named_error() {
    let source = "DEFINE CELL TYPE Bad (dim: 256, discrete: { x: u64 }, continuous: Float32[1]);\n\
MATCH HYPERCELL h: Bad OVER (r: Bad) SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 1.0) EMIT SECTION { r.x };\n";
    let error = sheaf_app::topological::execute_bulk(source).expect_err("dim 256 must fail");
    assert!(
        error.contains("topological dimension must be an integer in 0..255"),
        "{error}"
    );
}

#[test]
fn ddl_bad_continuous_dimension_returns_named_error() {
    let source = "DEFINE CELL TYPE Bad (dim: 0, discrete: { x: u64 }, continuous: Float32[0]);\n\
MATCH HYPERCELL h: Bad OVER (r: Bad) SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 1.0) EMIT SECTION { r.x };\n";
    let error = sheaf_app::topological::execute_bulk(source).expect_err("Float32[0] must fail");
    assert!(error.contains("continuous dimension must be in 1..1024"), "{error}");
}

#[test]
fn ddl_morphism_needs_a_dim_zero_source() {
    let query = "MATCH HYPERCELL h: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_id };\n";
    let source = format!(
        "{}\nDEFINE MORPHISM BadMorph: Customer -> Order USING PROJECTION {{ }} AND MATRIX [[1.0]];\n{query}",
        schema("trade_schema.tql")
    );
    let error = sheaf_app::topological::execute_bulk(&source).expect_err("dim-1 source must fail");
    assert!(
        error.contains("morphisms require a dim-0 source and a hypercell target"),
        "{error}"
    );
}

#[test]
fn ddl_duplicate_type_name_returns_named_error() {
    let query = "MATCH HYPERCELL h: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_id };\n";
    let source = format!(
        "{}\nDEFINE CELL TYPE CustomerRow (dim: 0, discrete: {{ c_id: u64 }}, continuous: Float32[1]);\n{query}",
        schema("trade_schema.tql")
    );
    let error = sheaf_app::topological::execute_bulk(&source).expect_err("duplicate type must fail");
    assert!(error.contains("duplicate type CustomerRow"), "{error}");
}

#[test]
fn insert_cell_fields_equal_the_customer_csv() {
    let rows = read_rows(&clean_a_dir().join("customer.csv"));
    let output = customer_query("", "r.c_id, r.c_name, r.c_segment, r.c_balance")
        .expect("customer scan");
    assert_eq!(output.rows.len(), rows.len());
    for (row, source) in output.rows.iter().zip(&rows) {
        assert_eq!(int(&row[0]), source[0].parse::<i64>().unwrap());
        assert_eq!(text(&row[1]), source[1]);
        assert_eq!(text(&row[2]), source[2]);
        assert!((float(&row[3]) - source[3].parse::<f64>().unwrap()).abs() < 1e-6);
    }
}

#[test]
fn insert_hypercell_fields_and_boundaries_equal_the_payment_csv() {
    let payments = read_rows(&data_dir().join("payment_rows.csv"));
    let output = payment_query(
        "",
        "p.tx_id, p.amount, p.risk, p.currency, p.memo, a.account_id, m.merchant_id, c.country_id",
    )
    .expect("payment three-face scan");
    assert_eq!(output.rows.len(), payments.len());
    for (row, source) in output.rows.iter().zip(&payments) {
        assert_eq!(int(&row[0]), source[0].parse::<i64>().unwrap());
        assert!((float(&row[1]) - source[4].parse::<f64>().unwrap()).abs() < 1e-4);
        assert_eq!(int(&row[2]), source[5].parse::<i64>().unwrap());
        assert_eq!(text(&row[3]), source[6]);
        if source[7].is_empty() {
            assert!(is_null(&row[4]), "empty memo must store NULL");
        } else {
            assert_eq!(text(&row[4]), source[7]);
        }
        assert_eq!(int(&row[5]), source[1].parse::<i64>().unwrap());
        assert_eq!(int(&row[6]), source[2].parse::<i64>().unwrap());
        assert_eq!(int(&row[7]), source[3].parse::<i64>().unwrap());
    }
}

#[test]
fn insert_boundary_list_is_order_sensitive() {
    let output = run_payment(
        "MATCH HYPERCELL p: Payment OVER (m: Merchant, a: Account, c: Country) \
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) \
EMIT SECTION { p.tx_id };",
    )
    .expect("wrong boundary order still runs");
    assert_eq!(output.stats.scanned_rows, 2000);
    assert_eq!(output.stats.candidate_rows, 0);
    assert!(output.rows.is_empty());
}

#[test]
fn insert_missing_boundary_cell_returns_named_error() {
    let source = format!(
        "{}INSERT HYPERCELL Payment(1) OVER BOUNDARY [Account(10999999), Merchant(20000001), Country(30000001)] DISCRETE {{ tx_id: 1, amount: 1.0, risk: 0, currency: \"USD\" }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n\
MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ p.tx_id }};\n",
        schema("payment_schema.tql")
    );
    let error = sheaf_app::topological::execute_bulk(&source).expect_err("missing face must fail");
    assert!(error.contains("missing boundary reference Account(10999999)"), "{error}");
}

#[test]
fn insert_duplicate_cell_id_returns_named_error() {
    let source = format!(
        "{}INSERT CELL CustomerRow(1000001) DISCRETE {{ c_id: 1, c_name: \"C1\", c_segment: \"BUILDING\", c_balance: 1.0 }} CONTINUOUS [1.0];\n\
INSERT CELL CustomerRow(1000001) DISCRETE {{ c_id: 1, c_name: \"C1\", c_segment: \"BUILDING\", c_balance: 1.0 }} CONTINUOUS [1.0];\n\
MATCH HYPERCELL h: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ r.c_id }};\n",
        schema("trade_schema.tql")
    );
    let error = sheaf_app::topological::execute_bulk(&source).expect_err("duplicate id must fail");
    assert!(error.contains("duplicate cell identifier 1000001"), "{error}");
}

#[test]
fn insert_invalid_discrete_literal_returns_named_error() {
    let source = format!(
        "{}INSERT CELL CustomerRow(1000001) DISCRETE {{ c_id: -1, c_name: \"C1\", c_segment: \"BUILDING\", c_balance: 1.0 }} CONTINUOUS [1.0];\n\
MATCH HYPERCELL h: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ r.c_id }};\n",
        schema("trade_schema.tql")
    );
    let error = sheaf_app::topological::execute_bulk(&source).expect_err("bad u64 must fail");
    assert!(error.contains("invalid discrete field CustomerRow.c_id"), "{error}");
}

#[test]
fn insert_boundary_without_morphism_returns_named_error() {
    let source = format!(
        "{}INSERT CELL OrderRow(2000001) DISCRETE {{ o_id: 1, o_customer: 1, o_status: \"F\", o_total: 1.0 }} CONTINUOUS [1.0];\n\
INSERT HYPERCELL Customer(1500001) OVER BOUNDARY [OrderRow(2000001)] DISCRETE {{ }} CONTINUOUS [1.0];\n\
MATCH HYPERCELL h: Customer OVER (r: OrderRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ r.o_id }};\n",
        schema("trade_schema.tql")
    );
    let error = sheaf_app::topological::execute_bulk(&source).expect_err("missing morphism fails");
    assert!(error.contains("missing morphism OrderRow -> Customer"), "{error}");
}

#[test]
fn insert_continuous_stalk_length_mismatch_returns_named_error() {
    let source = format!(
        "{}INSERT CELL CustomerRow(1000001) DISCRETE {{ c_id: 1, c_name: \"C1\", c_segment: \"BUILDING\", c_balance: 1.0 }} CONTINUOUS [1.0, 2.0];\n\
MATCH HYPERCELL h: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ r.c_id }};\n",
        schema("trade_schema.tql")
    );
    let error = sheaf_app::topological::execute_bulk(&source).expect_err("bad stalk fails");
    assert!(error.contains("invalid dimension or stalk for CustomerRow(1000001)"), "{error}");
}

#[test]
fn insert_hypercell_with_wrong_declared_stalk_size_returns_named_error() {
    let source = format!(
        "{}INSERT CELL Country(30000001) DISCRETE {{ country_id: 1, code: \"US\", region: \"NA\" }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n\
INSERT HYPERCELL Payment(1) OVER BOUNDARY [Country(30000001), Country(30000001), Country(30000001)] DISCRETE {{ tx_id: 1 }} CONTINUOUS [1.0];\n\
MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ p.tx_id }};\n",
        schema("payment_schema.tql")
    );
    let error = sheaf_app::topological::execute_bulk(&source).expect_err("bad hyper stalk fails");
    assert!(error.contains("invalid dimension or stalk for Payment(1)"), "{error}");
}
