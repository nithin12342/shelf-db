// Timestamp: 2026-12-21_09-16-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_ops_matrix_aggregates.rs - Phase 3 aggregate cases on the imported
// fixtures. Every expected value comes from an independent walk over the CSV
// rows or from the frozen expected JSON.

mod common;

use common::*;
use std::collections::BTreeMap;

fn customer_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("customer.csv"))
}

fn order_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("orders.csv"))
}

fn lineitem_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("lineitem.csv"))
}

fn payment_rows() -> Vec<Vec<String>> {
    read_rows(&data_dir().join("payment_rows.csv"))
}

fn prices() -> Vec<f64> {
    lineitem_rows().iter().map(|row| row[4].parse::<f64>().unwrap()).collect()
}

fn balances() -> Vec<f64> {
    customer_rows().iter().map(|row| row[3].parse::<f64>().unwrap()).collect()
}

#[test]
fn aggregate_avg_matches_the_frozen_customer_mean() {
    let frozen = expected();
    let sum = frozen["expected"]["dataset_a"]["customer_balance_sum"].as_f64().unwrap();
    let count = frozen["expected"]["dataset_a"]["customer_count"].as_f64().unwrap();
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { AVG(r.c_balance) };"),
    )
    .expect("AVG query");
    assert_eq!(columns(&output), vec!["AVG(r.c_balance)"]);
    assert_eq!(output.rows.len(), 1);
    assert!((float(&output.rows[0][0]) - sum / count).abs() < 1e-6);
}

#[test]
fn aggregate_sum_matches_the_frozen_lineitem_price_total() {
    let frozen = expected();
    let want = frozen["expected"]["dataset_a"]["lineitem_price_sum"].as_f64().unwrap();
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { SUM(r.l_price) };"),
    )
    .expect("SUM query");
    assert_eq!(output.rows.len(), 1);
    assert!((float(&output.rows[0][0]) - want).abs() < 1e-2);
    let oracle: f64 = prices().iter().sum();
    assert!((oracle - want).abs() < 1e-6);
}

#[test]
fn aggregate_min_matches_independent_order_total_minimum() {
    let oracle = order_rows()
        .iter()
        .map(|row| row[3].parse::<f64>().unwrap())
        .fold(f64::INFINITY, f64::min);
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL o: Order OVER (r: OrderRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { MIN(r.o_total) };"),
    )
    .expect("MIN query");
    assert_eq!(output.rows.len(), 1);
    assert!((float(&output.rows[0][0]) - oracle).abs() < 1e-6);
}

#[test]
fn aggregate_max_matches_independent_customer_balance_maximum() {
    let oracle = balances().into_iter().fold(f64::NEG_INFINITY, f64::max);
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { MAX(r.c_balance) };"),
    )
    .expect("MAX query");
    assert_eq!(output.rows.len(), 1);
    assert!((float(&output.rows[0][0]) - oracle).abs() < 1e-6);
}

#[test]
fn aggregate_edge_count_sum_min_and_max_match_the_fixture() {
    let frozen = expected();
    let want_sum = frozen["expected"]["dataset_e"]["edge_balance_sum"].as_f64().unwrap();
    let want_count = frozen["expected"]["dataset_e"]["count"].as_i64().unwrap();
    let output = edge_sql(
        "",
        "COUNT(r.e_id), SUM(r.e_balance), MIN(r.e_balance), MAX(r.e_balance)",
        "",
    )
    .expect("edge aggregates");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(int(&output.rows[0][0]), want_count);
    assert!((float(&output.rows[0][1]) - want_sum).abs() < 1e-4);
    let values: Vec<f64> = read_rows(&data_dir().join("edge_trade.csv"))
        .iter()
        .map(|row| row[3].parse::<f64>().unwrap())
        .collect();
    let expected_min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let expected_max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert!((float(&output.rows[0][2]) - expected_min).abs() < 1e-6);
    assert!((float(&output.rows[0][3]) - expected_max).abs() < 1e-6);
}

#[test]
fn aggregate_last_returns_the_final_scan_order_row() {
    let rows = lineitem_rows();
    let last_price = rows.last().unwrap()[4].parse::<f64>().unwrap();
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { LAST(r.l_price) };"),
    )
    .expect("LAST query");
    assert_eq!(output.rows.len(), 1);
    assert!((float(&output.rows[0][0]) - last_price).abs() < 1e-6);
}

#[test]
fn aggregate_count_distinct_matches_the_frozen_account_total() {
    let frozen = expected();
    let want = frozen["expected"]["dataset_b"]["payment_distinct_accounts"].as_i64().unwrap();
    let output = payment_query("", "COUNT(DISTINCT a.account_id)").expect("distinct count");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(int(&output.rows[0][0]), want);
    let mut unique: Vec<i64> = payment_rows()
        .iter()
        .map(|row| row[1].parse::<i64>().unwrap())
        .collect();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len() as i64, want);
}

#[test]
fn aggregate_median_matches_interpolated_quantile() {
    let oracle = quantile(prices(), 0.5);
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { MEDIAN(r.l_price) };"),
    )
    .expect("MEDIAN query");
    assert_eq!(output.rows.len(), 1);
    assert!((float(&output.rows[0][0]) - oracle).abs() < 1e-6);
}

#[test]
fn aggregate_stddev_matches_sample_standard_deviation() {
    let oracle = sample_stddev(&prices());
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { STDDEV(r.l_price) };"),
    )
    .expect("STDDEV query");
    assert_eq!(output.rows.len(), 1);
    assert!((float(&output.rows[0][0]) - oracle).abs() < 1e-6, "{} vs {oracle}", float(&output.rows[0][0]));
}

#[test]
fn aggregate_quantile_matches_linear_interpolation() {
    let oracle = quantile(balances(), 0.25);
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { QUANTILE(r.c_balance, 0.25) };"),
    )
    .expect("QUANTILE query");
    assert_eq!(columns(&output), vec!["QUANTILE(r.c_balance,0.25)"]);
    assert_eq!(output.rows.len(), 1);
    assert!((float(&output.rows[0][0]) - oracle).abs() < 1e-6);
}

#[test]
fn grouped_trade_multi_aggregate_matches_independent_segment_fold() {
    let rows = customer_rows();
    let mut oracle: BTreeMap<String, (Vec<f64>, f64)> = BTreeMap::new();
    for row in &rows {
        let slot = oracle.entry(row[2].clone()).or_insert((Vec::new(), 0.0));
        let value = row[3].parse::<f64>().unwrap();
        slot.0.push(value);
        slot.1 += value;
    }
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) GROUP BY r.c_segment SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_segment, AVG(r.c_balance), SUM(r.c_balance), MIN(r.c_balance), MAX(r.c_balance), COUNT(r.c_id) };"),
    )
    .expect("grouped trade aggregates");
    assert_eq!(output.rows.len(), oracle.len());
    for row in &output.rows {
        let key = text(&row[0]);
        let (values, sum) = &oracle[&key];
        let count = values.len() as i64;
        assert!((float(&row[1]) - sum / count as f64).abs() < 1e-6);
        assert!((float(&row[2]) - sum).abs() < 1e-4);
        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!((float(&row[3]) - min).abs() < 1e-6);
        assert!((float(&row[4]) - max).abs() < 1e-6);
        assert_eq!(int(&row[5]), count);
    }
}

#[test]
fn grouped_payment_risk_aggregates_match_independent_fold() {
    let frozen = expected();
    let mut oracle: BTreeMap<i64, (i64, f64)> = BTreeMap::new();
    for row in payment_rows() {
        let risk = row[5].parse::<i64>().unwrap();
        let slot = oracle.entry(risk).or_insert((0, 0.0));
        slot.0 += 1;
        slot.1 += row[4].parse::<f64>().unwrap();
    }
    let output = sheaf_app::topological::execute_bulk(
        &(payment_program()
            + "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) GROUP BY p.risk SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.risk, SUM(p.amount), COUNT(p.tx_id), AVG(p.amount) };"),
    )
    .expect("grouped risk aggregates");
    assert_eq!(output.rows.len(), oracle.len());
    for row in &output.rows {
        let risk = int(&row[0]);
        let (count, sum) = &oracle[&risk];
        assert_eq!(int(&row[2]), *count, "risk {risk}");
        assert!((float(&row[1]) - *sum).abs() < 1e-2, "risk {risk}");
        assert!((float(&row[3]) - *sum / *count as f64).abs() < 1e-6, "risk {risk}");
        if risk == 1 {
            let want = frozen["expected"]["dataset_b"]["payment_risk_1_sum"].as_f64().unwrap();
            assert!((float(&row[1]) - want).abs() < 1e-2);
        }
    }
}
