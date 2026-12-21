// Timestamp: 2026-12-21_09-16-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_ops_matrix_fold.rs - Phase 3 cases for GROUP BY, HAVING, ORDER BY, LIMIT,
// and OFFSET on the imported fixtures. Expected values come from independent
// Rust walks over the CSV rows.

mod common;

use common::*;
use std::collections::BTreeMap;

fn customer_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("customer.csv"))
}

fn payment_rows() -> Vec<Vec<String>> {
    read_rows(&data_dir().join("payment_rows.csv"))
}

fn edge_rows() -> Vec<Vec<String>> {
    read_rows(&data_dir().join("edge_trade.csv"))
}

fn segment_groups() -> BTreeMap<String, (i64, f64)> {
    let mut groups: BTreeMap<String, (i64, f64)> = BTreeMap::new();
    for row in customer_rows() {
        let slot = groups.entry(row[2].clone()).or_insert((0, 0.0));
        slot.0 += 1;
        slot.1 += row[3].parse::<f64>().unwrap();
    }
    groups
}

fn currency_groups() -> BTreeMap<String, (i64, f64)> {
    let mut groups: BTreeMap<String, (i64, f64)> = BTreeMap::new();
    for row in payment_rows() {
        let slot = groups.entry(row[6].clone()).or_insert((0, 0.0));
        slot.0 += 1;
        slot.1 += row[4].parse::<f64>().unwrap();
    }
    groups
}

fn category_groups() -> BTreeMap<String, (i64, f64)> {
    let merchants: BTreeMap<String, String> = read_rows(&data_dir().join("payment_merchants.csv"))
        .into_iter()
        .map(|row| (row[0].clone(), row[1].clone()))
        .collect();
    let mut groups: BTreeMap<String, (i64, f64)> = BTreeMap::new();
    for row in payment_rows() {
        let category = merchants[&row[2]].clone();
        let slot = groups.entry(category).or_insert((0, 0.0));
        slot.0 += 1;
        slot.1 += row[4].parse::<f64>().unwrap();
    }
    groups
}

#[test]
fn group_by_one_key_equals_independent_segment_fold() {
    let oracle = segment_groups();
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) GROUP BY r.c_segment SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_segment, COUNT(r.c_id), SUM(r.c_balance) };"),
    )
    .expect("segment fold");
    assert_eq!(output.rows.len(), oracle.len());
    let mut got: BTreeMap<String, (i64, f64)> = BTreeMap::new();
    for row in &output.rows {
        got.insert(text(&row[0]), (int(&row[1]), float(&row[2])));
    }
    assert_eq!(got.keys().collect::<Vec<_>>(), oracle.keys().collect::<Vec<_>>());
    for (key, (count, sum)) in &oracle {
        let (got_count, got_sum) = got[key];
        assert_eq!(got_count, *count, "{key}");
        assert!((got_sum - *sum).abs() < 1e-6, "{key}");
    }
}

#[test]
fn group_by_two_keys_equals_independent_segment_name_fold() {
    let rows = customer_rows();
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) GROUP BY r.c_segment, r.c_name SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_segment, r.c_name, COUNT(r.c_id) };"),
    )
    .expect("two-key fold");
    assert_eq!(output.rows.len(), rows.len());
    let mut got: BTreeMap<(String, String), i64> = BTreeMap::new();
    for row in &output.rows {
        got.insert((text(&row[0]), text(&row[1])), int(&row[2]));
    }
    for src in &rows {
        let key = (src[2].clone(), src[1].clone());
        assert_eq!(got[&key], 1, "{key:?}");
    }
}

#[test]
fn group_by_currency_fold_equals_independent_oracle() {
    let oracle = currency_groups();
    let output = run_payment(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) GROUP BY p.currency SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.currency, COUNT(p.tx_id), SUM(p.amount) };",
    )
    .expect("currency fold");
    assert_eq!(output.rows.len(), oracle.len());
    for row in &output.rows {
        let key = text(&row[0]);
        let (count, sum) = &oracle[&key];
        assert_eq!(int(&row[1]), *count, "{key}");
        assert!((float(&row[2]) - *sum).abs() < 1e-2, "{key}");
    }
}

#[test]
fn group_by_boundary_category_fold_equals_independent_oracle() {
    let oracle = category_groups();
    let output = run_payment(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) GROUP BY m.category SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { m.category, COUNT(p.tx_id), SUM(p.amount) };",
    )
    .expect("category fold");
    assert_eq!(output.rows.len(), oracle.len());
    for row in &output.rows {
        let key = text(&row[0]);
        let (count, sum) = &oracle[&key];
        assert_eq!(int(&row[1]), *count, "{key}");
        assert!((float(&row[2]) - *sum).abs() < 1e-2, "{key}");
    }
}

#[test]
fn having_count_filters_segment_groups() {
    let oracle = segment_groups();
    let expected: Vec<&String> = oracle
        .iter()
        .filter(|(_, (count, _))| *count > 35)
        .map(|(key, _)| key)
        .collect();
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) GROUP BY r.c_segment SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_segment, COUNT(r.c_id) } HAVING COUNT(r.c_id) > 35;"),
    )
    .expect("having count");
    let mut got: Vec<String> = output.rows.iter().map(|row| text(&row[0])).collect();
    got.sort();
    let mut want: Vec<String> = expected.iter().map(|key| key.to_string()).collect();
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn having_sum_filters_segment_groups() {
    let oracle = segment_groups();
    let mut want: Vec<String> = oracle
        .iter()
        .filter(|(_, (_, sum))| *sum > 150000.0)
        .map(|(key, _)| key.clone())
        .collect();
    want.sort();
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) GROUP BY r.c_segment SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_segment, SUM(r.c_balance) } HAVING SUM(r.c_balance) > 150000.0;"),
    )
    .expect("having sum");
    let mut got: Vec<String> = output.rows.iter().map(|row| text(&row[0])).collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn having_combines_key_and_aggregate_tests() {
    let oracle = segment_groups();
    let mut want: Vec<String> = oracle
        .iter()
        .filter(|(key, (count, _))| key.as_str() != "AUTOMOBILE" && *count >= 40)
        .map(|(key, _)| key.clone())
        .collect();
    want.sort();
    let output = sheaf_app::topological::execute_bulk(
        &(trade_program()
            + "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) GROUP BY r.c_segment SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_segment, COUNT(r.c_id), SUM(r.c_balance) } HAVING r.c_segment != \"AUTOMOBILE\" AND COUNT(r.c_id) >= 40;"),
    )
    .expect("combined having");
    let mut got: Vec<String> = output.rows.iter().map(|row| text(&row[0])).collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn having_sum_filters_currency_groups() {
    let oracle = currency_groups();
    let mut want: Vec<String> = oracle
        .iter()
        .filter(|(_, (_, sum))| *sum > 2350000.0)
        .map(|(key, _)| key.clone())
        .collect();
    want.sort();
    let output = run_payment(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) GROUP BY p.currency SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.currency, SUM(p.amount) } HAVING SUM(p.amount) > 2350000.0;",
    )
    .expect("having currency sum");
    let mut got: Vec<String> = output.rows.iter().map(|row| text(&row[0])).collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn order_by_ascending_matches_stable_sort() {
    let rows = customer_rows();
    let mut want: Vec<(i64, f64)> = rows
        .iter()
        .map(|row| (row[0].parse::<i64>().unwrap(), row[3].parse::<f64>().unwrap()))
        .collect();
    want.sort_by(|a, b| a.1.partial_cmp(&b.1).expect("finite balance"));
    let output = customer_sql("", "r.c_id, r.c_balance", " ORDER BY r.c_balance ASC")
        .expect("order asc");
    let got: Vec<(i64, f64)> = output
        .rows
        .iter()
        .map(|row| (int(&row[0]), float(&row[1])))
        .collect();
    assert_eq!(got.len(), want.len());
    for (a, b) in got.iter().zip(&want) {
        assert_eq!(a.0, b.0);
        assert!((a.1 - b.1).abs() < 1e-9);
    }
}

#[test]
fn order_by_descending_matches_stable_sort() {
    let rows = customer_rows();
    let mut want: Vec<(i64, f64)> = rows
        .iter()
        .map(|row| (row[0].parse::<i64>().unwrap(), row[3].parse::<f64>().unwrap()))
        .collect();
    want.sort_by(|a, b| b.1.partial_cmp(&a.1).expect("finite balance"));
    let output = customer_sql("", "r.c_id, r.c_balance", " ORDER BY r.c_balance DESC")
        .expect("order desc");
    let got: Vec<(i64, f64)> = output
        .rows
        .iter()
        .map(|row| (int(&row[0]), float(&row[1])))
        .collect();
    for (a, b) in got.iter().zip(&want) {
        assert_eq!(a.0, b.0);
        assert!((a.1 - b.1).abs() < 1e-9);
    }
}

#[test]
fn order_by_multi_key_matches_independent_sort() {
    let rows = payment_rows();
    let mut want: Vec<(i64, i64, f64)> = rows
        .iter()
        .map(|row| {
            (
                row[0].parse::<i64>().unwrap(),
                row[5].parse::<i64>().unwrap(),
                row[4].parse::<f64>().unwrap(),
            )
        })
        .collect();
    want.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then(b.2.partial_cmp(&a.2).expect("finite amount"))
    });
    let output = payment_sql("", "p.tx_id, p.risk, p.amount", " ORDER BY p.risk ASC, p.amount DESC")
        .expect("multi-key order");
    let got: Vec<(i64, i64, f64)> = output
        .rows
        .iter()
        .map(|row| (int(&row[0]), int(&row[1]), float(&row[2])))
        .collect();
    assert_eq!(got.len(), want.len());
    for (a, b) in got.iter().zip(&want) {
        assert_eq!(a.0, b.0);
        assert_eq!(a.1, b.1);
        assert!((a.2 - b.2).abs() < 1e-9);
    }
}

#[test]
fn order_by_edge_rows_descending_balance_then_id() {
    let rows = edge_rows();
    let mut want: Vec<(i64, f64)> = rows
        .iter()
        .map(|row| (row[0].parse::<i64>().unwrap(), row[3].parse::<f64>().unwrap()))
        .collect();
    want.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    let output = run_edge(
        "MATCH HYPERCELL e: Edge OVER (r: EdgeRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.e_id, r.e_balance } ORDER BY r.e_balance DESC, r.e_id ASC;",
    )
    .expect("edge order");
    let got: Vec<(i64, f64)> = output
        .rows
        .iter()
        .map(|row| (int(&row[0]), float(&row[1])))
        .collect();
    assert_eq!(got.len(), want.len());
    for (a, b) in got.iter().zip(&want) {
        assert_eq!(a.0, b.0);
        assert!((a.1 - b.1).abs() < 1e-9);
    }
}

#[test]
fn limit_ten_returns_first_ten_customers() {
    let output = customer_sql("", "r.c_id", " ORDER BY r.c_id ASC LIMIT 10").expect("limit 10");
    assert_eq!(
        output.rows.iter().map(|row| int(&row[0])).collect::<Vec<_>>(),
        (1..=10).collect::<Vec<_>>()
    );
}

#[test]
fn limit_with_offset_returns_the_expected_window() {
    let output = customer_sql("", "r.c_id", " ORDER BY r.c_id ASC LIMIT 5 OFFSET 10")
        .expect("limit offset");
    assert_eq!(
        output.rows.iter().map(|row| int(&row[0])).collect::<Vec<_>>(),
        (11..=15).collect::<Vec<_>>()
    );
}

#[test]
fn payment_descending_limit_with_offset_matches_sorted_slice() {
    let mut ids: Vec<i64> = payment_rows()
        .iter()
        .map(|row| row[0].parse::<i64>().unwrap())
        .collect();
    ids.sort_by(|a, b| b.cmp(a));
    let want = ids[3..10].to_vec();
    let output = payment_sql("", "p.tx_id", " ORDER BY p.tx_id DESC LIMIT 7 OFFSET 3")
        .expect("payment window");
    let got: Vec<i64> = output.rows.iter().map(|row| int(&row[0])).collect();
    assert_eq!(got, want);
}

#[test]
fn offset_near_the_end_and_zero_limit_are_exact() {
    let output = payment_sql("", "p.tx_id", " ORDER BY p.tx_id ASC LIMIT 5 OFFSET 1998")
        .expect("tail window");
    assert_eq!(
        output.rows.iter().map(|row| int(&row[0])).collect::<Vec<_>>(),
        vec![1999, 2000]
    );
    let zero = customer_sql("", "r.c_id", " ORDER BY r.c_id ASC LIMIT 0").expect("limit zero");
    assert!(zero.rows.is_empty());
}
