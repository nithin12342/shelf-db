// Timestamp: 2026-12-06_19-05-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// t_having_agg.rs - HAVING, COUNT(DISTINCT), MEDIAN, STDDEV, and QUANTILE over
// the production executor.
//
// Every test inserts real rows, calls `topological::execute_bulk`, and derives
// the expected value from the same input rows. The expected value is never a
// constant that the feature code also produces.

use std::collections::BTreeMap;

use sheaf_app::model::Value;
use sheaf_app::topological::execute_bulk;

type Row = (u64, &'static str, f64);

fn integer(value: &Value) -> i64 {
    match value {
        Value::Int(v) => *v,
        other => panic!("an integer value is required, found {other:?}"),
    }
}

fn float(value: &Value) -> f64 {
    match value {
        Value::Float(v) => *v,
        Value::Int(v) => *v as f64,
        other => panic!("a numeric value is required, found {other:?}"),
    }
}

fn text(value: &Value) -> &str {
    match value {
        Value::Text(v) => v,
        other => panic!("a text value is required, found {other:?}"),
    }
}

fn sale_program(rows: &[Row], emit: &str, having: Option<&str>) -> String {
    let mut source = String::from(
        "DEFINE CELL TYPE SaleRow (dim: 0, discrete: { s_id: u64, s_status: string, s_amount: f64 }, continuous: Float32[1]);\n\
         DEFINE HYPERCELL TYPE Sale (dim: 1, discrete: { }, continuous: Float32[1]);\n\
         DEFINE MORPHISM SaleRowToSale: SaleRow -> Sale USING PROJECTION { } AND MATRIX [[1.0]];\n",
    );
    for (id, status, amount) in rows {
        source.push_str(&format!(
            "INSERT CELL SaleRow({id}) DISCRETE {{ s_id: {id}, s_status: \"{status}\", s_amount: {amount} }} CONTINUOUS [1.0];\n"
        ));
    }
    for (id, ..) in rows {
        source.push_str(&format!(
            "INSERT HYPERCELL Sale({}) OVER BOUNDARY [SaleRow({id})] DISCRETE {{ }} CONTINUOUS [1.0];\n",
            7000 + id
        ));
    }
    let filter = match having {
        Some(text) => format!(" HAVING {text}"),
        None => String::new(),
    };
    source.push_str(&format!(
        "MATCH HYPERCELL t: Sale OVER (r: SaleRow) GROUP BY r.s_status SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ {emit} }}{filter};\n"
    ));
    source
}

fn sample_rows() -> Vec<Row> {
    vec![
        (1, "a", 10.0),
        (2, "a", 20.0),
        (3, "a", 30.0),
        (4, "b", 5.0),
        (5, "b", 15.0),
        (6, "c", 100.0),
        (7, "c", 100.0),
    ]
}

fn groups(rows: &[Row]) -> BTreeMap<&'static str, Vec<f64>> {
    let mut map: BTreeMap<&'static str, Vec<f64>> = BTreeMap::new();
    for (_, status, amount) in rows {
        map.entry(*status).or_default().push(*amount);
    }
    map
}

/// Linear-interpolation quantile, the definition PostgreSQL `percentile_cont`
/// uses.
fn quantile(sorted: &[f64], q: f64) -> f64 {
    let position = q * (sorted.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower as f64)
}

fn sorted_amounts(values: &[f64]) -> Vec<f64> {
    let mut out = values.to_vec();
    out.sort_by(|a, b| a.partial_cmp(b).expect("finite values"));
    out
}

fn sample_stddev(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let variance = values.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (n - 1.0);
    variance.sqrt()
}

fn sorted_statuses(output: &sheaf_app::model::QueryOutput) -> Vec<String> {
    let mut keys: Vec<String> = output.rows.iter().map(|row| text(&row[0]).to_string()).collect();
    keys.sort();
    keys
}

#[test]
fn having_on_sum_keeps_only_the_groups_above_the_threshold() {
    let rows = sample_rows();
    let expected: BTreeMap<&str, f64> = groups(&rows)
        .into_iter()
        .map(|(key, values)| (key, values.iter().sum::<f64>()))
        .filter(|(_, sum)| *sum > 30.0)
        .collect();
    let output = execute_bulk(&sale_program(
        &rows,
        "r.s_status, SUM(r.s_amount)",
        Some("SUM(r.s_amount) > 30.0"),
    ))
    .expect("HAVING on SUM must execute");
    let mut got: Vec<(String, f64)> = output
        .rows
        .iter()
        .map(|row| (text(&row[0]).to_string(), float(&row[1])))
        .collect();
    got.sort_by(|a, b| a.0.cmp(&b.0));
    let expected: Vec<(String, f64)> = expected.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    assert_eq!(got.len(), expected.len());
    for ((got_key, got_sum), (expected_key, expected_sum)) in got.iter().zip(&expected) {
        assert_eq!(got_key, expected_key);
        assert!((got_sum - expected_sum).abs() < 1e-9);
    }
}

#[test]
fn having_on_count_filters_by_group_size() {
    let rows = sample_rows();
    let expected: Vec<&str> = groups(&rows)
        .into_iter()
        .filter(|(_, values)| values.len() >= 3)
        .map(|(key, _)| key)
        .collect();
    let output = execute_bulk(&sale_program(
        &rows,
        "r.s_status, COUNT(r.s_id)",
        Some("COUNT(r.s_id) >= 3"),
    ))
    .expect("HAVING on COUNT must execute");
    assert_eq!(sorted_statuses(&output), {
        let mut keys: Vec<String> = expected.iter().map(|k| k.to_string()).collect();
        keys.sort();
        keys
    });
    let mut counts: Vec<i64> = output.rows.iter().map(|row| integer(&row[1])).collect();
    counts.sort();
    let mut expected_counts: Vec<i64> = groups(&rows)
        .values()
        .filter(|values| values.len() >= 3)
        .map(|values| values.len() as i64)
        .collect();
    expected_counts.sort();
    assert_eq!(counts, expected_counts);
}

#[test]
fn count_distinct_counts_unique_amounts_in_each_group() {
    let rows = sample_rows();
    let mut expected: Vec<(String, i64)> = groups(&rows)
        .into_iter()
        .map(|(key, values)| {
            let mut unique: Vec<f64> = values;
            unique.sort_by(|a, b| a.partial_cmp(b).expect("finite values"));
            unique.dedup_by(|a, b| a == b);
            (key.to_string(), unique.len() as i64)
        })
        .collect();
    expected.sort_by(|a, b| a.0.cmp(&b.0));
    let output = execute_bulk(&sale_program(
        &rows,
        "r.s_status, COUNT(DISTINCT r.s_amount)",
        None,
    ))
    .expect("COUNT DISTINCT must execute");
    let mut got: Vec<(String, i64)> = output
        .rows
        .iter()
        .map(|row| (text(&row[0]).to_string(), integer(&row[1])))
        .collect();
    got.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(got, expected);
}

#[test]
fn median_matches_the_interpolated_middle_value() {
    let rows = sample_rows();
    let mut expected: Vec<(String, f64)> = groups(&rows)
        .into_iter()
        .map(|(key, values)| (key.to_string(), quantile(&sorted_amounts(&values), 0.5)))
        .collect();
    expected.sort_by(|a, b| a.0.cmp(&b.0));
    let output = execute_bulk(&sale_program(&rows, "r.s_status, MEDIAN(r.s_amount)", None))
        .expect("MEDIAN must execute");
    let mut got: Vec<(String, f64)> = output
        .rows
        .iter()
        .map(|row| (text(&row[0]).to_string(), float(&row[1])))
        .collect();
    got.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(got.len(), expected.len());
    for ((got_key, got_value), (expected_key, expected_value)) in got.iter().zip(&expected) {
        assert_eq!(got_key, expected_key);
        assert!((got_value - expected_value).abs() < 1e-9);
    }
}

#[test]
fn stddev_matches_the_sample_standard_deviation() {
    let rows = sample_rows();
    let mut expected: Vec<(String, f64)> = groups(&rows)
        .into_iter()
        .map(|(key, values)| (key.to_string(), sample_stddev(&values)))
        .collect();
    expected.sort_by(|a, b| a.0.cmp(&b.0));
    let output = execute_bulk(&sale_program(&rows, "r.s_status, STDDEV(r.s_amount)", None))
        .expect("STDDEV must execute");
    let mut got: Vec<(String, f64)> = output
        .rows
        .iter()
        .map(|row| (text(&row[0]).to_string(), float(&row[1])))
        .collect();
    got.sort_by(|a, b| a.0.cmp(&b.0));
    for ((got_key, got_value), (expected_key, expected_value)) in got.iter().zip(&expected) {
        assert_eq!(got_key, expected_key);
        assert!((got_value - expected_value).abs() < 1e-9);
    }
}

#[test]
fn quantile_matches_linear_interpolation() {
    let rows = sample_rows();
    let mut expected: Vec<(String, f64)> = groups(&rows)
        .into_iter()
        .map(|(key, values)| (key.to_string(), quantile(&sorted_amounts(&values), 0.25)))
        .collect();
    expected.sort_by(|a, b| a.0.cmp(&b.0));
    let output = execute_bulk(&sale_program(
        &rows,
        "r.s_status, QUANTILE(r.s_amount, 0.25)",
        None,
    ))
    .expect("QUANTILE must execute");
    let mut got: Vec<(String, f64)> = output
        .rows
        .iter()
        .map(|row| (text(&row[0]).to_string(), float(&row[1])))
        .collect();
    got.sort_by(|a, b| a.0.cmp(&b.0));
    for ((got_key, got_value), (expected_key, expected_value)) in got.iter().zip(&expected) {
        assert_eq!(got_key, expected_key);
        assert!((got_value - expected_value).abs() < 1e-9);
    }
}

#[test]
fn an_aggregate_expression_in_emit_computes_the_group_average() {
    let rows = sample_rows();
    let mut expected: Vec<(String, f64)> = groups(&rows)
        .into_iter()
        .map(|(key, values)| {
            let sum: f64 = values.iter().sum();
            (key.to_string(), sum / values.len() as f64)
        })
        .collect();
    expected.sort_by(|a, b| a.0.cmp(&b.0));
    let output = execute_bulk(&sale_program(
        &rows,
        "r.s_status, SUM(r.s_amount) / COUNT(r.s_id)",
        None,
    ))
    .expect("an aggregate expression must execute");
    let mut got: Vec<(String, f64)> = output
        .rows
        .iter()
        .map(|row| (text(&row[0]).to_string(), float(&row[1])))
        .collect();
    got.sort_by(|a, b| a.0.cmp(&b.0));
    for ((got_key, got_value), (expected_key, expected_value)) in got.iter().zip(&expected) {
        assert_eq!(got_key, expected_key);
        assert!((got_value - expected_value).abs() < 1e-9);
    }
}

#[test]
fn having_combines_a_group_key_test_and_an_aggregate_test() {
    let rows = sample_rows();
    let expected: Vec<&str> = groups(&rows)
        .into_iter()
        .filter(|(key, values)| *key != "b" && values.iter().sum::<f64>() > 30.0)
        .map(|(key, _)| key)
        .collect();
    let output = execute_bulk(&sale_program(
        &rows,
        "r.s_status, SUM(r.s_amount)",
        Some("r.s_status != \"b\" AND SUM(r.s_amount) > 30.0"),
    ))
    .expect("a combined HAVING must execute");
    assert_eq!(sorted_statuses(&output), {
        let mut keys: Vec<String> = expected.iter().map(|k| k.to_string()).collect();
        keys.sort();
        keys
    });
}
