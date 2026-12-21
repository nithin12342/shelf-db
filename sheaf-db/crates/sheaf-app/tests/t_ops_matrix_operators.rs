// Timestamp: 2026-12-21_09-16-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_ops_matrix_operators.rs - Phase 3 topological operator cases on real
// Dataset A and Dataset B rows. Each expected result comes from an
// independent walk of the same CSV rows.
mod common;

use common::*;
use sheaf_app::model::Value;
use sheaf_app::topological;
use std::collections::{BTreeMap, BTreeSet};

fn dataset_b_operator_program(operator: &str) -> String {
    let mut source = String::from(
        "DEFINE CELL TYPE account (dim: 0, discrete: { id: u64, owner: string, country_code: string }, continuous: Float32[1]);\n\
DEFINE CELL TYPE merchant (dim: 0, discrete: { id: u64, category: string, risk_tier: u64 }, continuous: Float32[1]);\n\
DEFINE CELL TYPE country (dim: 0, discrete: { id: u64, code: string, region: string }, continuous: Float32[1]);\n",
    );
    let data = data_dir();
    for row in read_rows(&data.join("payment_accounts.csv")) {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL account({}) DISCRETE {{ id: {id}, owner: {}, country_code: {} }} CONTINUOUS [0.0];\n",
            1_000_000 + id, quote(&row[1]), quote(&row[2])
        ));
    }
    for row in read_rows(&data.join("payment_merchants.csv")) {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL merchant({}) DISCRETE {{ id: {id}, category: {}, risk_tier: {} }} CONTINUOUS [0.0];\n",
            2_000_000 + id, quote(&row[1]), row[2]
        ));
    }
    for row in read_rows(&data.join("payment_countries.csv")) {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL country({}) DISCRETE {{ id: {id}, code: {}, region: {} }} CONTINUOUS [0.0];\n",
            3_000_000 + id, quote(&row[1]), quote(&row[2])
        ));
    }
    source.push_str(operator);
    source
}

fn trade_operator_program(operator: &str) -> String {
    let mut source = String::from(
        "DEFINE CELL TYPE customer (dim: 0, discrete: { id: u64, name: string, segment: string, balance: f64 }, continuous: Float32[1]);\n\
DEFINE CELL TYPE orders (dim: 0, discrete: { id: u64, customer: u64, status: string, total: f64 }, continuous: Float32[1]);\n\
DEFINE CELL TYPE lineitem (dim: 0, discrete: { id: u64, orderkey: u64, part: u64, quantity: f64, price: f64, flag: string }, continuous: Float32[1]);\n",
    );
    for row in read_rows(&clean_a_dir().join("customer.csv")) {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL customer({}) DISCRETE {{ id: {id}, name: {}, segment: {}, balance: {} }} CONTINUOUS [0.0];\n",
            1_000_000 + id, quote(&row[1]), quote(&row[2]), row[3]
        ));
    }
    for row in read_rows(&clean_a_dir().join("orders.csv")) {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL orders({}) DISCRETE {{ id: {id}, customer: {}, status: {}, total: {} }} CONTINUOUS [0.0];\n",
            2_000_000 + id, row[1], quote(&row[2]), row[3]
        ));
    }
    for row in read_rows(&clean_a_dir().join("lineitem.csv")) {
        let id: u64 = row[0].parse().unwrap();
        source.push_str(&format!(
            "INSERT CELL lineitem({}) DISCRETE {{ id: {id}, orderkey: {}, part: {}, quantity: {}, price: {}, flag: {} }} CONTINUOUS [0.0];\n",
            3_000_000 + id, row[1], row[2], row[3], row[4], quote(&row[5])
        ));
    }
    source.push_str(operator);
    source
}

fn operator_int(value: &Value) -> i64 {
    match value {
        Value::Int(v) => *v,
        other => panic!("expected integer, got {other:?}"),
    }
}

fn rows_from(source: &str) -> Vec<Vec<Value>> {
    topological::execute_bulk(source)
        .unwrap_or_else(|error| panic!("topological operator failed: {error}"))
        .rows
}

fn trade_bfs_model() -> (BTreeMap<usize, BTreeSet<usize>>, BTreeSet<usize>) {
    let customers = read_rows(&clean_a_dir().join("customer.csv"));
    let orders = read_rows(&clean_a_dir().join("orders.csv"));
    let lines = read_rows(&clean_a_dir().join("lineitem.csv"));
    let customer_vertex: BTreeMap<u64, usize> = customers
        .iter()
        .enumerate()
        .map(|(index, row)| (row[0].parse().unwrap(), index))
        .collect();
    let order_offset = customers.len();
    let line_offset = order_offset + orders.len();
    let order_vertex: BTreeMap<u64, usize> = orders
        .iter()
        .enumerate()
        .map(|(index, row)| (row[0].parse().unwrap(), order_offset + index))
        .collect();
    let mut adjacency: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for (index, row) in orders.iter().enumerate() {
        let parent = customer_vertex[&row[1].parse::<u64>().unwrap()];
        adjacency.entry(order_offset + index).or_default().insert(parent);
    }
    for (index, row) in lines.iter().enumerate() {
        let parent = order_vertex[&row[1].parse::<u64>().unwrap()];
        adjacency.entry(line_offset + index).or_default().insert(parent);
    }
    let seeds: BTreeSet<usize> = (line_offset..line_offset + lines.len()).collect();
    (adjacency, seeds)
}

fn independent_bfs(
    adjacency: &BTreeMap<usize, BTreeSet<usize>>,
    seeds: BTreeSet<usize>,
    depth: usize,
) -> BTreeSet<usize> {
    let mut visited = seeds.clone();
    let mut current = seeds;
    for _ in 0..depth {
        let mut next = BTreeSet::new();
        for vertex in &current {
            if let Some(neighbors) = adjacency.get(vertex) {
                for neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        next.insert(*neighbor);
                    }
                }
            }
        }
        if next.is_empty() {
            break;
        }
        visited.extend(next.iter().copied());
        current = next;
    }
    current
}

#[test]
fn frontier_bfs_lineitem_depth_two_matches_independent_walk() {
    let (adjacency, seeds) = trade_bfs_model();
    let want: BTreeSet<i64> = independent_bfs(&adjacency, seeds, 2)
        .into_iter()
        .map(|vertex| vertex as i64)
        .collect();
    let got: BTreeSet<i64> = rows_from(&trade_operator_program("FRONTIER BFS lineitem DEPTH 2;"))
        .iter()
        .map(|row| operator_int(&row[0]))
        .collect();
    assert!(!got.is_empty());
    assert_eq!(got, want);
}

#[test]
fn pullback_join_trade_customer_order_matches_independent_equalizer() {
    let customers = read_rows(&clean_a_dir().join("customer.csv"));
    let orders = read_rows(&clean_a_dir().join("orders.csv"));
    let mut want: Vec<(i64, i64)> = Vec::new();
    for order in &orders {
        let left: i64 = order[1].parse().unwrap();
        for customer in &customers {
            let right: i64 = customer[0].parse().unwrap();
            if left == right {
                want.push((left, right));
            }
        }
    }
    want.sort();
    let mut got: Vec<(i64, i64)> =
        rows_from(&trade_operator_program("PULLBACK JOIN orders.customer WITH customer.id;"))
            .iter()
            .map(|row| (operator_int(&row[0]), operator_int(&row[1])))
            .collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn glue_sections_trade_customer_order_matches_independent_check() {
    let customers = read_rows(&clean_a_dir().join("customer.csv"));
    let orders = read_rows(&clean_a_dir().join("orders.csv"));
    let right: BTreeMap<i64, i64> = orders
        .iter()
        .map(|row| (row[0].parse().unwrap(), row[1].parse().unwrap()))
        .collect();
    let mut want: Vec<(i64, String)> = Vec::new();
    for customer in &customers {
        let id: i64 = customer[0].parse().unwrap();
        if let Some(value) = right.get(&id) {
            let label = if id == *value { "AGREE" } else { "NON_AGREEMENT" };
            want.push((id, label.to_string()));
        }
    }
    want.sort();
    let mut got: Vec<(i64, String)> =
        rows_from(&trade_operator_program("GLUE SECTIONS customer.id WITH orders.customer;"))
            .iter()
            .map(|row| (operator_int(&row[0]), row[3].text()))
            .collect();
    got.sort();
    assert_eq!(got, want);
    assert!(got.iter().any(|(_, label)| label == "AGREE"));
    assert!(got.iter().any(|(_, label)| label == "NON_AGREEMENT"));
}

#[test]
fn sample_by_trade_tables_matches_independent_buckets() {
    let customers = read_rows(&clean_a_dir().join("customer.csv"));
    let orders = read_rows(&clean_a_dir().join("orders.csv"));
    let lineitems = read_rows(&clean_a_dir().join("lineitem.csv"));
    let tables = [
        ("customer", &customers),
        ("orders", &orders),
        ("lineitem", &lineitems),
    ];
    let interval = 100i64;
    let mut want: Vec<(String, i64, i64)> = Vec::new();
    for (name, rows) in tables {
        let mut buckets: BTreeMap<i64, i64> = BTreeMap::new();
        for row in rows {
            let id: i64 = row[0].parse().unwrap();
            let bucket = id.div_euclid(interval);
            buckets.entry(bucket).and_modify(|v| *v = (*v).min(id)).or_insert(id);
        }
        for (bucket, id) in buckets {
            want.push((name.to_string(), bucket, id));
        }
    }
    want.sort();
    let mut got: Vec<(String, i64, i64)> = rows_from(&trade_operator_program("SAMPLE BY 100;"))
        .iter()
        .map(|row| (row[0].text(), operator_int(&row[1]), operator_int(&row[2])))
        .collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn latest_on_trade_customer_matches_independent_maximum() {
    let orders = read_rows(&clean_a_dir().join("orders.csv"));
    let mut want: BTreeMap<i64, i64> = BTreeMap::new();
    for order in &orders {
        let id: i64 = order[0].parse().unwrap();
        let key: i64 = order[1].parse().unwrap();
        want.entry(key).and_modify(|v| *v = (*v).max(id)).or_insert(id);
    }
    let got: BTreeMap<i64, i64> = rows_from(&trade_operator_program("LATEST ON orders.customer;"))
        .iter()
        .map(|row| (operator_int(&row[0]), operator_int(&row[1])))
        .collect();
    assert_eq!(got, want);
}

#[test]
fn asof_join_trade_order_customer_matches_independent_non_later_match() {
    let customers = read_rows(&clean_a_dir().join("customer.csv"));
    let orders = read_rows(&clean_a_dir().join("orders.csv"));
    let customer_ids: Vec<i64> = customers.iter().map(|row| row[0].parse().unwrap()).collect();
    let mut want: Vec<(i64, i64, i64)> = Vec::new();
    for order in &orders {
        let left: i64 = order[0].parse().unwrap();
        let key: i64 = order[1].parse().unwrap();
        if let Some(right) = customer_ids.iter().filter(|id| **id == key && **id <= left).max() {
            want.push((left, key, *right));
        }
    }
    want.sort();
    let mut got: Vec<(i64, i64, i64)> =
        rows_from(&trade_operator_program("ASOF JOIN orders.customer WITH customer.id;"))
            .iter()
            .map(|row| {
                (
                    operator_int(&row[0]),
                    operator_int(&row[1]),
                    operator_int(&row[2]),
                )
            })
            .collect();
    got.sort();
    assert_eq!(got, want);
    assert!(!got.is_empty());
}

#[test]
fn pullback_join_payment_account_country_matches_independent_equalizer() {
    let data = data_dir();
    let accounts = read_rows(&data.join("payment_accounts.csv"));
    let countries = read_rows(&data.join("payment_countries.csv"));
    let mut want: Vec<(String, String)> = Vec::new();
    for account in &accounts {
        for country in &countries {
            if account[2] == country[1] {
                want.push((account[2].clone(), country[1].clone()));
            }
        }
    }
    let mut got: Vec<(String, String)> = rows_from(&dataset_b_operator_program(
        "PULLBACK JOIN account.country_code WITH country.code;",
    ))
    .iter()
    .map(|row| (row[0].text(), row[1].text()))
    .collect();
    assert_eq!(got.len(), want.len());
    got.sort();
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn pullback_join_payment_account_merchant_id_matches_independent_equalizer() {
    let data = data_dir();
    let accounts = read_rows(&data.join("payment_accounts.csv"));
    let merchants = read_rows(&data.join("payment_merchants.csv"));
    let mut want: Vec<(i64, i64)> = Vec::new();
    for account in &accounts {
        let left: i64 = account[0].parse().unwrap();
        for merchant in &merchants {
            let right: i64 = merchant[0].parse().unwrap();
            if left == right {
                want.push((left, right));
            }
        }
    }
    want.sort();
    let mut got: Vec<(i64, i64)> = rows_from(&dataset_b_operator_program(
        "PULLBACK JOIN account.id WITH merchant.id;",
    ))
    .iter()
    .map(|row| (operator_int(&row[0]), operator_int(&row[1])))
    .collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn glue_sections_payment_account_country_matches_independent_check() {
    let data = data_dir();
    let accounts = read_rows(&data.join("payment_accounts.csv"));
    let countries = read_rows(&data.join("payment_countries.csv"));
    let right: BTreeMap<i64, String> = countries
        .iter()
        .map(|row| (row[0].parse().unwrap(), row[1].clone()))
        .collect();
    let mut want: Vec<(i64, String)> = Vec::new();
    for account in &accounts {
        let id: i64 = account[0].parse().unwrap();
        if let Some(code) = right.get(&id) {
            let label = if account[2] == *code { "AGREE" } else { "NON_AGREEMENT" };
            want.push((id, label.to_string()));
        }
    }
    want.sort();
    let mut got: Vec<(i64, String)> = rows_from(&dataset_b_operator_program(
        "GLUE SECTIONS account.country_code WITH country.code;",
    ))
    .iter()
    .map(|row| (operator_int(&row[0]), row[3].text()))
    .collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn sample_by_payment_tables_matches_independent_buckets() {
    let data = data_dir();
    let accounts = read_rows(&data.join("payment_accounts.csv"));
    let merchants = read_rows(&data.join("payment_merchants.csv"));
    let countries = read_rows(&data.join("payment_countries.csv"));
    let tables = [
        ("account", &accounts),
        ("merchant", &merchants),
        ("country", &countries),
    ];
    let interval = 50i64;
    let mut want: Vec<(String, i64, i64)> = Vec::new();
    for (name, rows) in tables {
        let mut buckets: BTreeMap<i64, i64> = BTreeMap::new();
        for row in rows {
            let id: i64 = row[0].parse().unwrap();
            let bucket = id.div_euclid(interval);
            buckets.entry(bucket).and_modify(|v| *v = (*v).min(id)).or_insert(id);
        }
        for (bucket, id) in buckets {
            want.push((name.to_string(), bucket, id));
        }
    }
    want.sort();
    let mut got: Vec<(String, i64, i64)> =
        rows_from(&dataset_b_operator_program("SAMPLE BY 50;"))
            .iter()
            .map(|row| (row[0].text(), operator_int(&row[1]), operator_int(&row[2])))
            .collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn latest_on_payment_account_country_matches_independent_maximum() {
    let accounts = read_rows(&data_dir().join("payment_accounts.csv"));
    let mut want: BTreeMap<String, i64> = BTreeMap::new();
    for account in &accounts {
        let id: i64 = account[0].parse().unwrap();
        want.entry(account[2].clone())
            .and_modify(|v| *v = (*v).max(id))
            .or_insert(id);
    }
    let got: BTreeMap<String, i64> =
        rows_from(&dataset_b_operator_program("LATEST ON account.country_code;"))
            .iter()
            .map(|row| (row[0].text(), operator_int(&row[1])))
            .collect();
    assert_eq!(got, want);
}

#[test]
fn asof_join_payment_account_country_matches_independent_match() {
    let data = data_dir();
    let accounts = read_rows(&data.join("payment_accounts.csv"));
    let countries = read_rows(&data.join("payment_countries.csv"));
    let mut want: Vec<(i64, String, i64)> = Vec::new();
    for account in &accounts {
        let left_id: i64 = account[0].parse().unwrap();
        let key = &account[2];
        let mut chosen: Option<i64> = None;
        for country in &countries {
            let right_id: i64 = country[0].parse().unwrap();
            if right_id <= left_id && &country[1] == key {
                chosen = Some(chosen.map_or(right_id, |best| best.max(right_id)));
            }
        }
        if let Some(right_id) = chosen {
            want.push((left_id, key.clone(), right_id));
        }
    }
    let got: Vec<(i64, String, i64)> = rows_from(&dataset_b_operator_program(
        "ASOF JOIN account.country_code WITH country.code;",
    ))
    .iter()
    .map(|row| {
        (
            operator_int(&row[0]),
            row[1].text(),
            operator_int(&row[2]),
        )
    })
    .collect();
    assert_eq!(got.len(), want.len());
    let mut got_sorted = got;
    let mut want_sorted = want;
    got_sorted.sort();
    want_sorted.sort();
    assert_eq!(got_sorted, want_sorted);
}

