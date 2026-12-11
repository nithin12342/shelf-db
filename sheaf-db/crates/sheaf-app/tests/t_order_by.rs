// Timestamp: 2026-12-06_17-52-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9d3b87e3d87c46d9f7e50847504037e1e287fe59
//
// t_order_by.rs - ORDER BY and LIMIT over the production executor.
//
// Each test inserts real rows, calls `topological::execute_bulk`, and derives
// the expected order from the same input rows. A constant does not produce the
// expected value.

use sheaf_app::model::Value;
use sheaf_app::topological::execute_bulk;

fn integer(value: &Value) -> i64 {
    match value {
        Value::Int(v) => *v,
        other => panic!("an integer value is required, found {other:?}"),
    }
}

fn text(value: &Value) -> &str {
    match value {
        Value::Text(v) => v,
        other => panic!("a text value is required, found {other:?}"),
    }
}

/// Build a complete program from the input rows. The clause text is appended
/// after the EMIT block, so the test can compare sort and slice forms.
fn reading_program(rows: &[(u64, i64)], clause: &str) -> String {
    let mut source = String::from(
        "DEFINE CELL TYPE ReadingRow (dim: 0, discrete: { r_id: u64, r_value: i64 }, continuous: Float32[1]);\n\
         DEFINE HYPERCELL TYPE Reading (dim: 1, discrete: { }, continuous: Float32[1]);\n\
         DEFINE MORPHISM ReadingRowToReading: ReadingRow -> Reading USING PROJECTION { } AND MATRIX [[1.0]];\n",
    );
    for (id, value) in rows {
        source.push_str(&format!(
            "INSERT CELL ReadingRow({id}) DISCRETE {{ r_id: {id}, r_value: {value} }} CONTINUOUS [1.0];\n"
        ));
    }
    for (id, _) in rows {
        source.push_str(&format!(
            "INSERT HYPERCELL Reading({}) OVER BOUNDARY [ReadingRow({id})] DISCRETE {{ }} CONTINUOUS [1.0];\n",
            1000 + id
        ));
    }
    source.push_str(&format!(
        "MATCH HYPERCELL x: Reading OVER (r: ReadingRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ r.r_id, r.r_value }} {clause};\n"
    ));
    source
}

#[test]
fn ascending_order_matches_the_sorted_input() {
    let rows = [(1u64, 30i64), (2, 10), (3, 20), (4, 40)];
    let mut expected: Vec<i64> = rows.iter().map(|(_, value)| *value).collect();
    expected.sort();
    let output = execute_bulk(&reading_program(&rows, "ORDER BY r.r_value"))
        .expect("ascending order must execute");
    let got: Vec<i64> = output.rows.iter().map(|row| integer(&row[1])).collect();
    assert_eq!(got, expected);
    assert_eq!(output.rows.len(), rows.len());
}

#[test]
fn descending_order_with_limit_and_offset_returns_the_exact_window() {
    let rows = [(1u64, 30i64), (2, 10), (3, 20), (4, 40)];
    let mut ordered: Vec<i64> = rows.iter().map(|(_, value)| *value).collect();
    ordered.sort_by(|a, b| b.cmp(a));
    let expected: Vec<i64> = ordered[1..3].to_vec();
    let output = execute_bulk(&reading_program(
        &rows,
        "ORDER BY r.r_value DESC LIMIT 2 OFFSET 1",
    ))
    .expect("descending order with a window must execute");
    let got: Vec<i64> = output.rows.iter().map(|row| integer(&row[1])).collect();
    assert_eq!(got, expected);
}

#[test]
fn grouped_order_by_group_key_sorts_the_folded_rows() {
    let rows = [
        (1u64, "beta", 5i64),
        (2, "alpha", 7),
        (3, "beta", 11),
        (4, "gamma", 13),
    ];
    // Derive the expected groups and sums from the same input rows.
    let mut keys: Vec<&str> = rows.iter().map(|(_, key, _)| *key).collect();
    keys.sort_unstable();
    keys.dedup();
    let mut expected: Vec<(String, i64)> = keys
        .into_iter()
        .map(|key| {
            let sum: i64 = rows
                .iter()
                .filter(|(_, row_key, _)| *row_key == key)
                .map(|(_, _, amount)| *amount)
                .sum();
            (key.to_string(), sum)
        })
        .collect();
    expected.sort_by(|a, b| b.0.cmp(&a.0));

    let mut source = String::from(
        "DEFINE CELL TYPE SaleRow (dim: 0, discrete: { s_id: u64, s_status: string, s_amount: i64 }, continuous: Float32[1]);\n\
         DEFINE HYPERCELL TYPE Sale (dim: 1, discrete: { }, continuous: Float32[1]);\n\
         DEFINE MORPHISM SaleRowToSale: SaleRow -> Sale USING PROJECTION { } AND MATRIX [[1.0]];\n",
    );
    for (id, status, amount) in rows {
        source.push_str(&format!(
            "INSERT CELL SaleRow({id}) DISCRETE {{ s_id: {id}, s_status: \"{status}\", s_amount: {amount} }} CONTINUOUS [1.0];\n"
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Sale({}) OVER BOUNDARY [SaleRow({id})] DISCRETE {{ }} CONTINUOUS [1.0];\n",
            2000 + id
        ));
    }
    source.push_str(
        "MATCH HYPERCELL s: Sale OVER (r: SaleRow) GROUP BY r.s_status SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.s_status, SUM(r.s_amount) } ORDER BY r.s_status DESC;\n",
    );

    let output = execute_bulk(&source).expect("grouped order must execute");
    let got: Vec<(String, i64)> = output
        .rows
        .iter()
        .map(|row| (text(&row[0]).to_string(), integer(&row[1])))
        .collect();
    assert_eq!(got, expected);
}
