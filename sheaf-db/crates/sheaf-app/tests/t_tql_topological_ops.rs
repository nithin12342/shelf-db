// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// t_tql_topological_ops - first-class TQL topological operators on the real
// trilateral CSV rows. Each expected value comes from an independent walk of
// the same rows. No expected value is a constant in the feature or the test.

use sheaf_app::model::Value;
use sheaf_app::topological;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("results")
        .join("trilateral_same_env_2026-11-29_18-07-30")
        .join("data_clean")
}

fn read_rows(file: &str) -> Vec<Vec<String>> {
    let path = data_dir().join(file);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        .collect()
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Build a complete program: typed DDL, one INSERT per real CSV row, then the
/// operator under test. The executor parses and loads this program unchanged.
fn program(operator: &str) -> String {
    let mut source = String::new();
    source.push_str("DEFINE CELL TYPE customer ( dim: 0, discrete: { id: u64, name: string, segment: string, balance: f64 }, continuous: Float32[1] );\n");
    source.push_str("DEFINE CELL TYPE orders ( dim: 0, discrete: { id: u64, customer: u64, status: string, total: f64 }, continuous: Float32[1] );\n");
    source.push_str("DEFINE CELL TYPE lineitem ( dim: 0, discrete: { id: u64, orderkey: u64, part: u64, quantity: f64, price: f64, flag: string }, continuous: Float32[1] );\n");
    // The executor keys cells globally, so each relation gets a disjoint
    // identifier range. The discrete `id` field stays the real CSV value.
    for row in read_rows("customer.csv") {
        source.push_str(&format!(
            "INSERT CELL customer({}) DISCRETE {{ id: {}, name: {}, segment: {}, balance: {} }} CONTINUOUS [ 0.0 ];\n",
            1_000_000 + row[0].parse::<u64>().unwrap(), row[0], quote(&row[1]), quote(&row[2]), row[3]
        ));
    }
    for row in read_rows("orders.csv") {
        source.push_str(&format!(
            "INSERT CELL orders({}) DISCRETE {{ id: {}, customer: {}, status: {}, total: {} }} CONTINUOUS [ 0.0 ];\n",
            2_000_000 + row[0].parse::<u64>().unwrap(), row[0], row[1], quote(&row[2]), row[3]
        ));
    }
    for row in read_rows("lineitem.csv") {
        source.push_str(&format!(
            "INSERT CELL lineitem({}) DISCRETE {{ id: {}, orderkey: {}, part: {}, quantity: {}, price: {}, flag: {} }} CONTINUOUS [ 0.0 ];\n",
            3_000_000 + row[0].parse::<u64>().unwrap(), row[0], row[1], row[2], row[3], row[4], quote(&row[5])
        ));
    }
    source.push_str(operator);
    source
}

fn run(operator: &str) -> Vec<Vec<Value>> {
    let source = program(operator);
    topological::execute_bulk(&source)
        .unwrap_or_else(|error| panic!("executor rejected '{operator}': {error}"))
        .rows
}

fn error_for(operator: &str) -> String {
    let source = program(operator);
    topological::execute_bulk(&source)
        .expect_err("unsupported syntax must return an explicit error")
}

fn int(value: &Value) -> i64 {
    match value {
        Value::Int(v) => *v,
        other => panic!("expected integer, got {}", other.text()),
    }
}

struct Model {
    customer: Vec<Vec<String>>,
    orders: Vec<Vec<String>>,
    lineitem: Vec<Vec<String>>,
    adjacency: BTreeMap<usize, BTreeSet<usize>>,
    line_offset: usize,
}

fn model() -> Model {
    let customer = read_rows("customer.csv");
    let orders = read_rows("orders.csv");
    let lineitem = read_rows("lineitem.csv");
    let mut customer_vertex = BTreeMap::new();
    for (index, row) in customer.iter().enumerate() {
        customer_vertex.insert(row[0].parse::<u64>().unwrap(), index);
    }
    let order_offset = customer.len();
    let line_offset = order_offset + orders.len();
    let mut order_vertex = BTreeMap::new();
    for (index, row) in orders.iter().enumerate() {
        order_vertex.insert(row[0].parse::<u64>().unwrap(), order_offset + index);
    }
    let mut adjacency: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for (index, row) in orders.iter().enumerate() {
        let order = order_offset + index;
        let parent = customer_vertex[&row[1].parse::<u64>().unwrap()];
        adjacency.entry(order).or_default().insert(parent);
    }
    for (index, row) in lineitem.iter().enumerate() {
        let line = line_offset + index;
        let parent = order_vertex[&row[1].parse::<u64>().unwrap()];
        adjacency.entry(line).or_default().insert(parent);
    }
    Model { customer, orders, lineitem, adjacency, line_offset }
}

/// Independent layer walk. It repeats the last non-empty layer when the next
/// layer is empty, which is the stopping rule of the production frontier.
fn independent_bfs(adjacency: &BTreeMap<usize, BTreeSet<usize>>, seeds: BTreeSet<usize>, depth: usize) -> BTreeSet<usize> {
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
fn frontier_bfs_matches_independent_walk() {
    let model = model();
    let seeds: BTreeSet<usize> = (model.line_offset..model.line_offset + model.lineitem.len()).collect();
    let want: BTreeSet<i64> = independent_bfs(&model.adjacency, seeds, 2)
        .into_iter()
        .map(|vertex| vertex as i64)
        .collect();
    let got: BTreeSet<i64> = run("FRONTIER BFS lineitem DEPTH 2;")
        .iter()
        .map(|row| int(&row[0]))
        .collect();
    assert_eq!(got, want);
    assert!(!got.is_empty(), "the walk must admit real vertices");
}

#[test]
fn pullback_join_matches_independent_equalizer() {
    let model = model();
    let mut want: Vec<(i64, i64)> = Vec::new();
    for order in &model.orders {
        for customer in &model.customer {
            let left = order[1].parse::<i64>().unwrap();
            let right = customer[0].parse::<i64>().unwrap();
            if left == right {
                want.push((left, right));
            }
        }
    }
    want.sort();
    let mut got: Vec<(i64, i64)> = run("PULLBACK JOIN orders.customer WITH customer.id;")
        .iter()
        .map(|row| (int(&row[0]), int(&row[1])))
        .collect();
    got.sort();
    assert_eq!(got, want);
    assert!(!got.is_empty(), "the equalizer must keep real pairs");
}

#[test]
fn glue_sections_reports_independent_agreement() {
    let model = model();
    let mut right = BTreeMap::new();
    for order in &model.orders {
        right.insert(order[0].parse::<i64>().unwrap(), order[1].parse::<i64>().unwrap());
    }
    let mut want: Vec<(i64, String)> = Vec::new();
    for customer in &model.customer {
        let id = customer[0].parse::<i64>().unwrap();
        if let Some(value) = right.get(&id) {
            let label = if id == *value { "AGREE" } else { "NON_AGREEMENT" };
            want.push((id, label.to_string()));
        }
    }
    want.sort();
    let mut got: Vec<(i64, String)> = run("GLUE SECTIONS customer.id WITH orders.customer;")
        .iter()
        .map(|row| (int(&row[0]), row[3].text()))
        .collect();
    got.sort();
    assert_eq!(got, want);
    assert!(got.iter().any(|(_, label)| label == "AGREE"));
    assert!(got.iter().any(|(_, label)| label == "NON_AGREEMENT"));
}

#[test]
fn sample_by_matches_first_id_in_each_independent_bucket() {
    let model = model();
    let tables = [
        ("customer", &model.customer),
        ("orders", &model.orders),
        ("lineitem", &model.lineitem),
    ];
    let interval = 100i64;
    let mut want: Vec<(String, i64, i64)> = Vec::new();
    for (name, rows) in tables {
        let mut buckets: BTreeMap<i64, i64> = BTreeMap::new();
        for row in rows {
            let id = row[0].parse::<i64>().unwrap();
            let bucket = id.div_euclid(interval);
            buckets.entry(bucket).and_modify(|v| *v = (*v).min(id)).or_insert(id);
        }
        for (bucket, id) in buckets {
            want.push((name.to_string(), bucket, id));
        }
    }
    want.sort();
    let mut got: Vec<(String, i64, i64)> = run("SAMPLE BY 100;")
        .iter()
        .map(|row| (row[0].text(), int(&row[1]), int(&row[2])))
        .collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn latest_on_matches_independent_maximum_per_key() {
    let model = model();
    let mut want: BTreeMap<i64, i64> = BTreeMap::new();
    for order in &model.orders {
        let id = order[0].parse::<i64>().unwrap();
        let key = order[1].parse::<i64>().unwrap();
        want.entry(key).and_modify(|v| *v = (*v).max(id)).or_insert(id);
    }
    let got: BTreeMap<i64, i64> = run("LATEST ON orders.customer;")
        .iter()
        .map(|row| (int(&row[0]), int(&row[1])))
        .collect();
    assert_eq!(got, want);
}

#[test]
fn asof_join_matches_independent_non_later_match() {
    let model = model();
    let mut customers: Vec<i64> = model.customer.iter().map(|row| row[0].parse::<i64>().unwrap()).collect();
    customers.sort();
    let mut want: Vec<(i64, i64, i64)> = Vec::new();
    for order in &model.orders {
        let left = order[0].parse::<i64>().unwrap();
        let key = order[1].parse::<i64>().unwrap();
        if let Some(&right) = customers.iter().filter(|id| **id == key && **id <= left).max() {
            want.push((left, key, right));
        }
    }
    want.sort();
    let mut got: Vec<(i64, i64, i64)> = run("ASOF JOIN orders.customer WITH customer.id;")
        .iter()
        .map(|row| (int(&row[0]), int(&row[1]), int(&row[2])))
        .collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn unsupported_syntax_returns_named_causes() {
    let depth = error_for("FRONTIER BFS lineitem DEPTH 0;");
    assert!(depth.contains("DEPTH 0"), "{depth}");
    assert!(depth.contains("at least 1"), "{depth}");

    let source = error_for("FRONTIER BFS missing DEPTH 2;");
    assert!(source.contains("customer, orders, or lineitem"), "{source}");

    let field = error_for("PULLBACK JOIN orders.missing WITH customer.id;");
    assert!(field.contains("unknown field 'missing'"), "{field}");

    let interval = error_for("SAMPLE BY 0;");
    assert!(interval.contains("interval 0"), "{interval}");
}

#[test]
fn existing_match_syntax_still_parses() {
    let source = "MATCH HYPERCELL h : h OVER ( p : p ) SOLVE HARMONIC ( REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0 ) EMIT SECTION { p.id };";
    let parsed = sheaf_query::syntax::parser::parse_program(source);
    assert!(parsed.is_ok(), "existing MATCH syntax regressed: {:?}", parsed.err());
    assert!(matches!(
        parsed.unwrap().stmts.first(),
        Some(sheaf_query::syntax::ast::Stmt::Query(_))
    ));
}
