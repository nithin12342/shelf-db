// Timestamp: 2026-12-06_19-05-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// t_scalar_expr.rs - field-to-field compare, arithmetic, NULL, and LIKE over
// the production executor.
//
// Every test inserts real rows, calls `topological::execute_bulk`, and derives
// the expected value from the same input rows. The expected value is never a
// constant that the feature code also produces.

use sheaf_app::model::Value;
use sheaf_app::topological::execute_bulk;

type Row = (u64, f64, i64, &'static str, Option<&'static str>);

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

fn boolean(value: &Value) -> bool {
    match value {
        Value::Bool(v) => *v,
        other => panic!("a boolean value is required, found {other:?}"),
    }
}

fn quote(value: &str) -> String {
    format!("\"{value}\"")
}

/// Build a complete program from the input rows. Each optional field is
/// omitted when it is None, which makes the stored value NULL.
fn line_program(rows: &[Row], where_clause: Option<&str>, emit: &str) -> String {
    let mut source = String::from(
        "DEFINE CELL TYPE LineRow (dim: 0, discrete: { l_id: u64, l_price: f64, l_qty: i64, l_status: string, l_note: string }, continuous: Float32[1]);\n\
         DEFINE HYPERCELL TYPE Line (dim: 1, discrete: { }, continuous: Float32[1]);\n\
         DEFINE MORPHISM LineRowToLine: LineRow -> Line USING PROJECTION { } AND MATRIX [[1.0]];\n",
    );
    for (id, price, qty, status, note) in rows {
        let note_field = match note {
            Some(text) => format!(", l_note: {}", quote(text)),
            None => String::new(),
        };
        source.push_str(&format!(
            "INSERT CELL LineRow({id}) DISCRETE {{ l_id: {id}, l_price: {price}, l_qty: {qty}, l_status: {} {note_field} }} CONTINUOUS [1.0];\n",
            quote(status)
        ));
    }
    for (id, ..) in rows {
        source.push_str(&format!(
            "INSERT HYPERCELL Line({}) OVER BOUNDARY [LineRow({id})] DISCRETE {{ }} CONTINUOUS [1.0];\n",
            5000 + id
        ));
    }
    let filter = match where_clause {
        Some(text) => format!(" WHERE {text}"),
        None => String::new(),
    };
    source.push_str(&format!(
        "MATCH HYPERCELL t: Line OVER (r: LineRow){filter} SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ {emit} }};\n"
    ));
    source
}

fn sample_rows() -> Vec<Row> {
    vec![
        (1, 10.0, 2, "ok", Some("abc")),
        (2, 5.5, 4, "bad", Some("xyz")),
        (3, 7.0, 1, "ok", Some("AB")),
        (4, 2.0, 9, "ok", None),
    ]
}

#[test]
fn field_to_field_comparison_filters_with_the_left_field_on_the_left() {
    let rows = sample_rows();
    let expected: Vec<i64> = rows
        .iter()
        .filter(|(id, _, qty, _, _)| *id as i64 > *qty)
        .map(|(id, ..)| *id as i64)
        .collect();
    let output = execute_bulk(&line_program(&rows, Some("r.l_id > r.l_qty"), "r.l_id"))
        .expect("a field-to-field comparison must execute");
    let got: Vec<i64> = output.rows.iter().map(|row| integer(&row[0])).collect();
    assert_eq!(got, expected);
}

#[test]
fn arithmetic_emit_returns_the_product_of_the_same_input_fields() {
    let rows = sample_rows();
    let expected: Vec<(i64, f64)> = rows
        .iter()
        .map(|(id, price, qty, _, _)| (*id as i64, price * *qty as f64))
        .collect();
    let output = execute_bulk(&line_program(&rows, None, "r.l_id, r.l_price * r.l_qty"))
        .expect("an arithmetic emit must execute");
    assert_eq!(output.columns, vec!["r.l_id".to_string(), "expr0".to_string()]);
    for (row, (id, product)) in output.rows.iter().zip(&expected) {
        assert_eq!(integer(&row[0]), *id);
        assert!((float(&row[1]) - product).abs() < 1e-9);
    }
    assert_eq!(output.rows.len(), expected.len());
}

#[test]
fn parenthesized_arithmetic_in_where_compares_the_computed_value() {
    let rows = sample_rows();
    let expected: Vec<i64> = rows
        .iter()
        .filter(|(_, price, qty, _, _)| price * *qty as f64 > 15.0)
        .map(|(id, ..)| *id as i64)
        .collect();
    let output = execute_bulk(&line_program(
        &rows,
        Some("(r.l_price * r.l_qty) > 15.0"),
        "r.l_id",
    ))
    .expect("a parenthesized arithmetic predicate must execute");
    let got: Vec<i64> = output.rows.iter().map(|row| integer(&row[0])).collect();
    assert_eq!(got, expected);
}

#[test]
fn an_omitted_field_reads_as_null_and_is_null_returns_true() {
    let rows = sample_rows();
    let expected: Vec<(i64, bool)> = rows
        .iter()
        .map(|(id, _, _, _, note)| (*id as i64, note.is_none()))
        .collect();
    let output = execute_bulk(&line_program(&rows, None, "r.l_id, r.l_note IS NULL"))
        .expect("IS NULL must execute");
    for (row, (id, is_null)) in output.rows.iter().zip(&expected) {
        assert_eq!(integer(&row[0]), *id);
        assert_eq!(boolean(&row[1]), *is_null);
    }
}

#[test]
fn is_not_null_is_the_exact_negation_of_is_null() {
    let rows = sample_rows();
    let expected: Vec<(i64, bool)> = rows
        .iter()
        .map(|(id, _, _, _, note)| (*id as i64, note.is_some()))
        .collect();
    let output = execute_bulk(&line_program(&rows, None, "r.l_id, r.l_note IS NOT NULL"))
        .expect("IS NOT NULL must execute");
    for (row, (id, present)) in output.rows.iter().zip(&expected) {
        assert_eq!(integer(&row[0]), *id);
        assert_eq!(boolean(&row[1]), *present);
    }
}

#[test]
fn like_matches_the_prefix_and_skips_null() {
    let rows = sample_rows();
    let expected: Vec<i64> = rows
        .iter()
        .filter(|(_, _, _, _, note)| note.is_some_and(|text| text.starts_with("ab")))
        .map(|(id, ..)| *id as i64)
        .collect();
    let output = execute_bulk(&line_program(&rows, Some("r.l_note LIKE \"ab%\""), "r.l_id"))
        .expect("LIKE must execute");
    let got: Vec<i64> = output.rows.iter().map(|row| integer(&row[0])).collect();
    assert_eq!(got, expected);
}

#[test]
fn ilike_folds_case_and_not_like_negates_the_match() {
    let rows = sample_rows();
    let expected: Vec<i64> = rows
        .iter()
        .filter(|(_, _, _, _, note)| note.is_some_and(|text| text.to_lowercase().starts_with("ab")))
        .map(|(id, ..)| *id as i64)
        .collect();
    let output = execute_bulk(&line_program(&rows, Some("r.l_note ILIKE \"ab%\""), "r.l_id"))
        .expect("ILIKE must execute");
    let got: Vec<i64> = output.rows.iter().map(|row| integer(&row[0])).collect();
    assert_eq!(got, expected);

    let expected_not: Vec<i64> = rows
        .iter()
        .filter(|(_, _, _, _, note)| note.is_some_and(|text| !text.starts_with("ab")))
        .map(|(id, ..)| *id as i64)
        .collect();
    let negated = execute_bulk(&line_program(&rows, Some("r.l_note NOT LIKE \"ab%\""), "r.l_id"))
        .expect("NOT LIKE must execute");
    let got_not: Vec<i64> = negated.rows.iter().map(|row| integer(&row[0])).collect();
    assert_eq!(got_not, expected_not);
}

#[test]
fn a_null_field_passes_neither_equality_nor_inequality() {
    let rows = sample_rows();
    let equal: Vec<i64> = rows
        .iter()
        .filter(|(_, _, _, _, note)| note.is_some_and(|text| text == "abc"))
        .map(|(id, ..)| *id as i64)
        .collect();
    let output = execute_bulk(&line_program(&rows, Some("r.l_note == \"abc\""), "r.l_id"))
        .expect("an equality predicate must execute");
    let got: Vec<i64> = output.rows.iter().map(|row| integer(&row[0])).collect();
    assert_eq!(got, equal);

    let unequal: Vec<i64> = rows
        .iter()
        .filter(|(_, _, _, _, note)| note.is_some_and(|text| text != "abc"))
        .map(|(id, ..)| *id as i64)
        .collect();
    let negated = execute_bulk(&line_program(&rows, Some("r.l_note != \"abc\""), "r.l_id"))
        .expect("an inequality predicate must execute");
    let got_negated: Vec<i64> = negated.rows.iter().map(|row| integer(&row[0])).collect();
    assert_eq!(got_negated, unequal);
}
