// Timestamp: 2026-12-21_09-16-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_ops_matrix_match_where.rs - Phase 3 cases for MATCH boundaries, WHERE
// predicates, and RESTRICT rules. Every expected value is computed from the
// fixture CSV rows with an independent Rust walk.

mod common;

use common::*;

fn order_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("orders.csv"))
}

fn lineitem_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("lineitem.csv"))
}

fn customer_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("customer.csv"))
}

fn payment_rows() -> Vec<Vec<String>> {
    read_rows(&data_dir().join("payment_rows.csv"))
}

fn edge_rows() -> Vec<Vec<String>> {
    read_rows(&data_dir().join("edge_trade.csv"))
}

fn ids_of(output: &sheaf_app::model::QueryOutput) -> Vec<i64> {
    output.rows.iter().map(|row| int(&row[0])).collect()
}

fn trade_count(where_clause: &str) -> usize {
    trade_query(where_clause, "r.o_id").expect("trade count query").rows.len()
}

fn line_count(where_clause: &str) -> usize {
    lineitem_query(where_clause, "r.l_id").expect("lineitem count query").rows.len()
}

fn customer_count(where_clause: &str) -> usize {
    customer_query(where_clause, "r.c_id").expect("customer count query").rows.len()
}

fn payment_count(where_clause: &str) -> usize {
    payment_query(where_clause, "p.tx_id").expect("payment count query").rows.len()
}

fn two_face_program() -> String {
    let mut source = String::from(
        "DEFINE CELL TYPE Account (dim: 0, discrete: { account_id: u64, owner: string, country_code: string }, continuous: Float32[4]);\n\
DEFINE CELL TYPE Merchant (dim: 0, discrete: { merchant_id: u64, category: string, risk_tier: u64 }, continuous: Float32[4]);\n\
DEFINE HYPERCELL TYPE TwoFace (dim: 2, discrete: { t_id: u64 }, continuous: Float32[4]);\n\
DEFINE MORPHISM AccountToTwoFace: Account -> TwoFace USING PROJECTION { account_id -> t_id } AND MATRIX [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];\n\
DEFINE MORPHISM MerchantToTwoFace: Merchant -> TwoFace USING PROJECTION { merchant_id -> t_id } AND MATRIX [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];\n",
    );
    let data = data_dir();
    for row in read_rows(&data.join("payment_accounts.csv")) {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL Account({}) DISCRETE {{ account_id: {id}, owner: {}, country_code: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            10_000_000 + id, quote(&row[1]), quote(&row[2])
        ));
    }
    for row in read_rows(&data.join("payment_merchants.csv")) {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL Merchant({}) DISCRETE {{ merchant_id: {id}, category: {}, risk_tier: {} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            20_000_000 + id, quote(&row[1]), row[2]
        ));
    }
    for row in payment_rows().iter().take(200) {
        let id: u64 = row[0].parse().unwrap();
        let account: u64 = row[1].parse().unwrap();
        let merchant: u64 = row[2].parse().unwrap();
        source.push_str(&format!(
            "INSERT HYPERCELL TwoFace({}) OVER BOUNDARY [Account({}), Merchant({})] DISCRETE {{ t_id: {id} }} CONTINUOUS [1.0, 2.0, 3.0, 4.0];\n",
            40_000_000 + id, 10_000_000 + account, 20_000_000 + merchant
        ));
    }
    source
}

#[test]
fn match_one_boundary_customer_matches_csv() {
    let rows = customer_rows();
    let output = customer_query("", "r.c_id, r.c_segment, r.c_balance").expect("customer scan");
    assert_eq!(output.stats.candidate_rows, 100);
    assert_eq!(output.rows.len(), rows.len());
    for (got, source) in output.rows.iter().zip(&rows) {
        assert_eq!(int(&got[0]), source[0].parse::<i64>().unwrap());
        assert_eq!(text(&got[1]), source[2]);
        assert!((float(&got[2]) - source[3].parse::<f64>().unwrap()).abs() < 1e-6);
    }
}

#[test]
fn match_one_boundary_lineitem_matches_csv() {
    let rows = lineitem_rows();
    let output = lineitem_query("", "r.l_id, r.l_order, r.l_part, r.l_quantity, r.l_price, r.l_return")
        .expect("lineitem scan");
    assert_eq!(output.stats.candidate_rows, 800);
    assert_eq!(output.rows.len(), rows.len());
    for (got, source) in output.rows.iter().zip(&rows) {
        assert_eq!(int(&got[0]), source[0].parse::<i64>().unwrap());
        assert_eq!(int(&got[1]), source[1].parse::<i64>().unwrap());
        assert_eq!(int(&got[2]), source[2].parse::<i64>().unwrap());
        assert!((float(&got[3]) - source[3].parse::<f64>().unwrap()).abs() < 1e-6);
        assert!((float(&got[4]) - source[4].parse::<f64>().unwrap()).abs() < 1e-6);
        assert_eq!(text(&got[5]), source[5]);
    }
}

#[test]
fn match_two_boundaries_matches_real_payment_rows() {
    let rows = payment_rows();
    let mut source = two_face_program();
    source.push_str(
        "MATCH HYPERCELL t: TwoFace OVER (a: Account, m: Merchant) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.t_id, a.account_id, m.merchant_id };\n",
    );
    let output = sheaf_app::topological::execute_bulk(&source).expect("two-face scan");
    assert_eq!(output.stats.candidate_rows, 200);
    assert_eq!(output.rows.len(), 200);
    for (got, src) in output.rows.iter().zip(rows.iter().take(200)) {
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        assert_eq!(int(&got[1]), src[1].parse::<i64>().unwrap());
        assert_eq!(int(&got[2]), src[2].parse::<i64>().unwrap());
    }
}

#[test]
fn match_three_boundaries_payment_matches_csv() {
    let rows = payment_rows();
    let output = payment_query(
        "",
        "p.tx_id, a.account_id, m.merchant_id, c.country_id, p.currency, p.risk",
    )
    .expect("three-face scan");
    assert_eq!(output.stats.candidate_rows, 2000);
    assert_eq!(output.rows.len(), rows.len());
    for (got, src) in output.rows.iter().zip(&rows) {
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        assert_eq!(int(&got[1]), src[1].parse::<i64>().unwrap());
        assert_eq!(int(&got[2]), src[2].parse::<i64>().unwrap());
        assert_eq!(int(&got[3]), src[3].parse::<i64>().unwrap());
        assert_eq!(text(&got[4]), src[6]);
        assert_eq!(int(&got[5]), src[5].parse::<i64>().unwrap());
    }
}

#[test]
fn match_with_fewer_over_faces_returns_no_candidate() {
    let output = run_payment(
        "MATCH HYPERCELL p: Payment OVER (a: Account) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.tx_id, a.account_id };",
    )
    .expect("face count mismatch still runs");
    assert_eq!(output.stats.scanned_rows, 2000);
    assert_eq!(output.stats.candidate_rows, 0);
    assert!(output.rows.is_empty());
}

#[test]
fn match_unknown_hypercell_type_returns_named_error() {
    let result = run_trade(
        "MATCH HYPERCELL h: Missing OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_id };",
    );
    let error = result.expect_err("unknown type must fail");
    assert!(error.contains("unknown hypercell type 'Missing'"), "{error}");
}

#[test]
fn where_status_equals_filter_matches_frozen_count() {
    let frozen = expected();
    let want = frozen["expected"]["dataset_a"]["orders_where_status_F"].as_i64().unwrap() as usize;
    assert_eq!(trade_count("r.o_status == \"F\""), want);
    let oracle = order_rows().iter().filter(|r| r[2] == "F").count();
    assert_eq!(want, oracle);
}

#[test]
fn where_total_greater_than_matches_frozen_count() {
    let frozen = expected();
    let want = frozen["expected"]["dataset_a"]["orders_total_gt_200000"].as_i64().unwrap() as usize;
    assert_eq!(trade_count("r.o_total > 200000.0"), want);
    let oracle = order_rows()
        .iter()
        .filter(|r| r[3].parse::<f64>().unwrap() > 200000.0)
        .count();
    assert_eq!(want, oracle);
}

#[test]
fn where_amount_less_than_matches_csv() {
    let oracle = payment_rows()
        .iter()
        .filter(|r| r[4].parse::<f64>().unwrap() < -4980.0)
        .count();
    assert_eq!(payment_count("p.amount < -4980.0"), oracle);
}

#[test]
fn where_amount_greater_equal_matches_csv() {
    let oracle = payment_rows()
        .iter()
        .filter(|r| r[4].parse::<f64>().unwrap() >= -4950.0)
        .count();
    assert_eq!(payment_count("p.amount >= -4950.0"), oracle);
}

#[test]
fn where_risk_not_equal_matches_csv() {
    let oracle = payment_rows().iter().filter(|r| r[5] != "1").count();
    assert_eq!(payment_count("p.risk != 1"), oracle);
}

#[test]
fn where_risk_less_equal_matches_csv() {
    let oracle = payment_rows()
        .iter()
        .filter(|r| r[5].parse::<i64>().unwrap() <= 0)
        .count();
    assert_eq!(payment_count("p.risk <= 0"), oracle);
}

#[test]
fn where_and_combines_two_tests() {
    let oracle = payment_rows()
        .iter()
        .filter(|r| r[5] == "1" && r[4].parse::<f64>().unwrap() > -4900.0)
        .count();
    assert_eq!(payment_count("p.risk == 1 AND p.amount > -4900.0"), oracle);
}

#[test]
fn where_or_combines_two_tests() {
    let oracle = payment_rows()
        .iter()
        .filter(|r| r[5] == "1" || r[4].parse::<f64>().unwrap() > -4900.0)
        .count();
    assert_eq!(payment_count("p.risk == 1 OR p.amount > -4900.0"), oracle);
}

#[test]
fn where_not_negates_a_predicate() {
    let frozen = expected();
    let want = frozen["expected"]["dataset_a"]["lineitem_count"].as_i64().unwrap()
        - frozen["expected"]["dataset_a"]["lineitem_flag_R"].as_i64().unwrap();
    let oracle = lineitem_rows().iter().filter(|r| r[5] != "R").count();
    assert_eq!(line_count("NOT (r.l_return == \"R\")"), oracle);
    assert_eq!(oracle as i64, want);
}

#[test]
fn where_negative_balance_filter_on_edge_rows() {
    let frozen = expected();
    let want = frozen["expected"]["dataset_e"]["edge_balance_negative"].as_i64().unwrap() as usize;
    let output = run_edge(
        "MATCH HYPERCELL e: Edge OVER (r: EdgeRow) WHERE r.e_balance < 0.0 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.e_id, r.e_balance };",
    )
    .expect("edge filter query");
    assert_eq!(output.rows.len(), want);
    let oracle: Vec<i64> = edge_rows()
        .iter()
        .filter(|r| r[3].parse::<f64>().unwrap() < 0.0)
        .map(|r| r[0].parse::<i64>().unwrap())
        .collect();
    assert_eq!(ids_of(&output), oracle);
}

#[test]
fn where_arithmetic_multiply_matches_csv() {
    let oracle = lineitem_rows()
        .iter()
        .filter(|r| r[4].parse::<f64>().unwrap() * r[3].parse::<f64>().unwrap() > 10000.0)
        .count();
    assert_eq!(line_count("r.l_price * r.l_quantity > 10000.0"), oracle);
}

#[test]
fn where_arithmetic_divide_matches_csv() {
    let oracle = order_rows()
        .iter()
        .filter(|r| r[3].parse::<f64>().unwrap() / 2.0 > 150000.0)
        .count();
    assert_eq!(trade_count("r.o_total / 2.0 > 150000.0"), oracle);
}

#[test]
fn where_arithmetic_add_matches_csv() {
    let oracle = customer_rows()
        .iter()
        .filter(|r| r[3].parse::<f64>().unwrap() + 100.0 > 5000.0)
        .count();
    assert_eq!(customer_count("r.c_balance + 100.0 > 5000.0"), oracle);
}

#[test]
fn where_arithmetic_subtract_matches_csv() {
    let oracle = lineitem_rows()
        .iter()
        .filter(|r| r[4].parse::<f64>().unwrap() - r[3].parse::<f64>().unwrap() > 500.0)
        .count();
    assert_eq!(line_count("r.l_price - r.l_quantity > 500.0"), oracle);
}

#[test]
fn where_like_prefix_matches_csv() {
    let oracle = payment_rows().iter().filter(|r| r[6].starts_with('E')).count();
    assert_eq!(payment_count("p.currency LIKE \"E%\""), oracle);
}

#[test]
fn where_not_like_matches_csv() {
    let oracle = payment_rows().iter().filter(|r| !r[6].starts_with('E')).count();
    assert_eq!(payment_count("p.currency NOT LIKE \"E%\""), oracle);
}

#[test]
fn where_ilike_matches_case_insensitively() {
    let oracle = payment_rows()
        .iter()
        .filter(|r| {
            let text = r[6].to_ascii_lowercase();
            text.starts_with('e') && text.ends_with('r')
        })
        .count();
    assert_eq!(payment_count("p.currency ILIKE \"e%r\""), oracle);
}

#[test]
fn where_is_null_and_is_not_null_match_empty_fixture_fields() {
    let frozen = expected();
    let empty = frozen["expected"]["dataset_e"]["edge_segment_empty"].as_i64().unwrap() as usize;
    let sql = "MATCH HYPERCELL e: Edge OVER (r: EdgeRow) WHERE r.e_segment IS NULL SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.e_id };";
    let nulls = sheaf_app::topological::execute_bulk(&(dataset_e_program() + sql))
        .expect("IS NULL query");
    assert_eq!(nulls.rows.len(), empty);
    let oracle: Vec<i64> = edge_rows()
        .iter()
        .filter(|r| r[2].is_empty())
        .map(|r| r[0].parse::<i64>().unwrap())
        .collect();
    assert_eq!(ids_of(&nulls), oracle);
    let not_sql = "MATCH HYPERCELL e: Edge OVER (r: EdgeRow) WHERE r.e_segment IS NOT NULL SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.e_id };";
    let present = sheaf_app::topological::execute_bulk(&(dataset_e_program() + not_sql))
        .expect("IS NOT NULL query");
    assert_eq!(present.rows.len(), 12 - empty);
}

#[test]
fn restrict_to_one_face_drops_other_boundary_emit_columns() {
    let rows = payment_rows();
    let output = run_payment(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) RESTRICT TO BOUNDARY (a) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.tx_id, a.account_id, m.merchant_id, c.country_id };",
    )
    .expect("restricted query");
    assert_eq!(columns(&output), vec!["p.tx_id", "a.account_id"]);
    assert_eq!(output.rows.len(), rows.len());
    for (got, src) in output.rows.iter().zip(&rows) {
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        assert_eq!(int(&got[1]), src[1].parse::<i64>().unwrap());
    }
}

#[test]
fn restrict_to_two_faces_keeps_both_and_drops_the_third() {
    let rows = payment_rows();
    let output = run_payment(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) RESTRICT TO BOUNDARY (m, c) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.tx_id, a.account_id, m.merchant_id, c.country_id };",
    )
    .expect("two-face restrict query");
    assert_eq!(columns(&output), vec!["p.tx_id", "m.merchant_id", "c.country_id"]);
    assert_eq!(output.rows.len(), rows.len());
    for (got, src) in output.rows.iter().zip(&rows) {
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        assert_eq!(int(&got[1]), src[2].parse::<i64>().unwrap());
        assert_eq!(int(&got[2]), src[3].parse::<i64>().unwrap());
    }
}

#[test]
fn restrict_unknown_variable_returns_named_error() {
    let result = run_payment(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) RESTRICT TO BOUNDARY (z) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.tx_id };",
    );
    let error = result.expect_err("unknown restrict var must fail");
    assert!(error.contains("RESTRICT of unbound var 'z'"), "{error}");
}

#[test]
fn restrict_duplicate_variable_returns_named_error() {
    let result = run_payment(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) RESTRICT TO BOUNDARY (a, a) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.tx_id };",
    );
    let error = result.expect_err("duplicate restrict var must fail");
    assert!(error.contains("RESTRICT requires unique boundary variables"), "{error}");
}

#[test]
fn empty_over_list_returns_named_error() {
    let result = run_payment(
        "MATCH HYPERCELL p: Payment OVER () SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.tx_id };",
    );
    let error = result.expect_err("empty OVER list must fail");
    assert!(error.contains("OVER requires 1..64 boundary variables"), "{error}");
}
