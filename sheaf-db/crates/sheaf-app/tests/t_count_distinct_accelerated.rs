// Timestamp: 2026-12-11_15-33-22 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// t_count_distinct_accelerated.rs - the dense-key COUNT(DISTINCT) adapter.
//
// Each test builds TQL text from real rows in orders.csv, runs the production
// executor, and derives the expected distinct count from those same rows.
// No constant in this file produces an expected aggregate result.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use sheaf_app::model::{QueryOutput, Value};
use sheaf_app::topological::execute_bulk;

const SOLVE: &str =
    "SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005)";

/// One real order row: status, customer key, and order total.
#[derive(Clone)]
struct Order {
    status: String,
    customer: i64,
    total: f64,
}

/// The literal form written into the `key` field for one row.
#[derive(Clone, Copy)]
enum KeyForm {
    Int,
    IntegralFloat,
    MixedInt,
    MixedFloat,
    Text,
    NegativeInt,
    FractionalFloat,
    Huge(i64),
}

fn orders() -> Vec<Order> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean/orders.csv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!("unsupported: cannot read the real order rows {}: {error}", path.display())
    });
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&str> = line.split(',').collect();
            Order {
                status: fields[2].trim().to_string(),
                customer: fields[1].trim().parse().expect("an integer customer key"),
                total: fields[3].trim().parse().expect("a real order total"),
            }
        })
        .collect()
}

/// Return the TQL literal and its canonical equality token. The token follows
/// `tql_eval::compare`: an integer and an integral float of the same value are
/// one key, and text never equals a number.
fn key_of(order: &Order, form: KeyForm) -> (String, String) {
    match form {
        KeyForm::Int | KeyForm::MixedInt => (
            order.customer.to_string(),
            format!("n:{}", order.customer),
        ),
        KeyForm::IntegralFloat => {
            let whole = order.total.trunc() as i64;
            (format!("{whole}.0"), format!("n:{whole}"))
        }
        KeyForm::MixedFloat => (
            format!("{}.0", order.customer),
            format!("n:{}", order.customer),
        ),
        KeyForm::Text => (
            format!("\"C{}\"", order.customer),
            format!("t:C{}", order.customer),
        ),
        KeyForm::NegativeInt => (
            format!("-{}", order.customer),
            format!("n:-{}", order.customer),
        ),
        KeyForm::FractionalFloat => {
            let whole = order.total.trunc() as i64;
            (format!("{whole}.5"), format!("f:{whole}.5"))
        }
        KeyForm::Huge(value) => (value.to_string(), format!("n:{value}")),
    }
}

fn program(rows: &[(Order, KeyForm)], key_type: &str) -> String {
    let mut source = format!(
        "DEFINE CELL TYPE OrderRow (dim: 0, discrete: {{ o_id: u64, o_status: string, key: {key_type} }}, continuous: Float32[1]);\n\n\
         DEFINE HYPERCELL TYPE Order (dim: 1, discrete: {{ }}, continuous: Float32[1]);\n\n\
         DEFINE MORPHISM OrderRowToOrder: OrderRow -> Order USING PROJECTION {{ }} AND MATRIX [[1.0]];\n"
    );
    for (index, (order, form)) in rows.iter().enumerate() {
        let (literal, _) = key_of(order, *form);
        let id = index + 1;
        source.push_str(&format!(
            "INSERT CELL OrderRow({id}) DISCRETE {{ o_id: {id}, o_status: \"{status}\", key: {literal} }} CONTINUOUS [1.0];\n",
            status = order.status
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Order({hid}) OVER BOUNDARY [OrderRow({id})] DISCRETE {{ }} CONTINUOUS [1.0];\n",
            hid = 900_000 + id
        ));
    }
    source.push_str(&format!(
        "MATCH HYPERCELL t: Order OVER (r: OrderRow) GROUP BY r.o_status {SOLVE} EMIT SECTION {{ r.o_status, COUNT(DISTINCT r.key) }};\n"
    ));
    source
}

fn run(rows: &[(Order, KeyForm)], key_type: &str) -> QueryOutput {
    let output = execute_bulk(&program(rows, key_type))
        .unwrap_or_else(|error| panic!("unsupported: the TQL program failed: {error}"));
    assert_eq!(output.columns, ["r.o_status", "COUNT_DISTINCT(r.key)"]);
    output
}

fn actual_counts(output: &QueryOutput) -> BTreeMap<String, i64> {
    output
        .rows
        .iter()
        .map(|row| {
            let status = match &row[0] {
                Value::Text(v) => v.clone(),
                other => panic!("the group key must be text, found {other:?}"),
            };
            let count = match &row[1] {
                Value::Int(v) => *v,
                other => panic!("COUNT DISTINCT must be an integer, found {other:?}"),
            };
            (status, count)
        })
        .collect()
}

fn expected_counts(rows: &[(Order, KeyForm)]) -> BTreeMap<String, i64> {
    let mut groups: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (order, form) in rows {
        let (_, token) = key_of(order, *form);
        groups.entry(order.status.clone()).or_default().insert(token);
    }
    groups
        .into_iter()
        .map(|(status, keys)| (status, keys.len() as i64))
        .collect()
}

fn assert_counts(output: &QueryOutput, rows: &[(Order, KeyForm)]) {
    assert_eq!(actual_counts(output), expected_counts(rows));
}

fn fallback_reported(output: &QueryOutput) -> bool {
    output.plan.iter().any(|line| {
        line.starts_with("COUNT DISTINCT:") && line.contains("fallback observed=true")
    })
}

fn dense_reported(output: &QueryOutput) -> bool {
    output.plan.iter().any(|line| {
        line.starts_with("COUNT DISTINCT:") && line.contains("fallback observed=false")
    })
}

#[test]
fn dense_integer_keys_match_distinct_real_customer_keys() {
    let rows: Vec<(Order, KeyForm)> = orders()
        .into_iter()
        .map(|order| (order, KeyForm::Int))
        .collect();
    let output = run(&rows, "f64");
    assert_counts(&output, &rows);
    assert!(dense_reported(&output), "a dense run must report no fallback");
    assert!(!fallback_reported(&output));
}

#[test]
fn integral_float_keys_match_distinct_real_order_totals() {
    let rows: Vec<(Order, KeyForm)> = orders()
        .into_iter()
        .map(|order| (order, KeyForm::IntegralFloat))
        .collect();
    let output = run(&rows, "f64");
    assert_counts(&output, &rows);
    assert!(dense_reported(&output), "integral floats use the dense index");
    assert!(!fallback_reported(&output));
}

#[test]
fn mixed_integer_and_integral_float_keys_compare_equal() {
    let real = orders();
    let mut rows = Vec::new();
    for order in real.iter().take(24) {
        rows.push((order.clone(), KeyForm::MixedInt));
        rows.push((order.clone(), KeyForm::MixedFloat));
    }
    let output = run(&rows, "f64");
    assert_counts(&output, &rows);
    assert!(dense_reported(&output), "both numeric forms stay dense");
}

#[test]
fn text_keys_use_the_hash_bucket_fallback() {
    let rows: Vec<(Order, KeyForm)> = orders()
        .into_iter()
        .map(|order| (order, KeyForm::Text))
        .collect();
    let output = run(&rows, "string");
    assert_counts(&output, &rows);
    assert!(fallback_reported(&output), "text keys must report the fallback");
    assert!(!dense_reported(&output));
}

#[test]
fn negative_integers_and_fractional_floats_use_the_reported_fallback() {
    let real = orders();
    let mut rows = Vec::new();
    for order in real.iter().take(24) {
        rows.push((order.clone(), KeyForm::NegativeInt));
        rows.push((order.clone(), KeyForm::FractionalFloat));
    }
    let output = run(&rows, "f64");
    assert_counts(&output, &rows);
    assert!(fallback_reported(&output), "non-dense numbers must report fallback");
}

#[test]
fn the_fallback_report_distinguishes_dense_and_text_runs() {
    let real = orders();
    let dense_rows: Vec<(Order, KeyForm)> = real
        .iter()
        .map(|order| (order.clone(), KeyForm::Int))
        .collect();
    let text_rows: Vec<(Order, KeyForm)> = real
        .iter()
        .map(|order| (order.clone(), KeyForm::Text))
        .collect();
    let dense_output = run(&dense_rows, "f64");
    let text_output = run(&text_rows, "string");
    assert!(dense_reported(&dense_output));
    assert!(!fallback_reported(&dense_output));
    assert!(fallback_reported(&text_output));
    assert!(!dense_reported(&text_output));
}

#[test]
fn a_dense_key_past_the_declared_bound_reports_unsupported() {
    let real = orders();
    let largest = real.iter().map(|order| order.customer).max().expect("a real key");
    let beyond = largest.saturating_mul(1_000_000_000);
    let rows = vec![
        (real[0].clone(), KeyForm::Int),
        (real[1].clone(), KeyForm::Huge(beyond)),
    ];
    let error = execute_bulk(&program(&rows, "f64"))
        .expect_err("a key past the dense bound must not resize the index");
    assert!(error.contains("unsupported"), "unexpected error: {error}");
}
