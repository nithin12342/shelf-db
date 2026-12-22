// Timestamp: 2026-12-22_16-17-19 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: c85184b788a9d9b54ab8b7b187f4fc794cf9fff6
//
// t_aggregate_expr_tql.rs - production parse and execute of an aggregate
// over a scalar arithmetic expression in EMIT SECTION.
//
// The expected result is derived from the inserted rows. No constant in the
// feature code or in this test produces the expected value.

use sheaf_app::model::Value;
use sheaf_app::topological::execute_bulk;
use sheaf_query::ir::fiber_plan::FiberPlan;

const TQL_QUERY: &str = "MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) EMIT SECTION { SUM(r.l_extendedprice * (1.0 - r.l_discount)) };";

fn lineitem_program(rows: &[(u64, f64, f64)]) -> String {
    let mut source = String::from(
        "DEFINE CELL TYPE LineItemRow (dim: 0, discrete: { l_row_id: u64, l_extendedprice: f64, l_discount: f64 }, continuous: Float32[4]);\n\
         DEFINE HYPERCELL TYPE LineItem (dim: 1, discrete: { l_id: u64 }, continuous: Float32[4]);\n\
         DEFINE MORPHISM RowToLineItem: LineItemRow -> LineItem USING PROJECTION { l_row_id -> l_id } AND MATRIX [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];\n",
    );
    for (id, price, discount) in rows {
        source.push_str(&format!(
            "INSERT CELL LineItemRow({id}) DISCRETE {{ l_row_id: {id}, l_extendedprice: {price}, l_discount: {discount} }} CONTINUOUS [1.0, 0.0, 0.0, 0.0];\n"
        ));
    }
    for (id, ..) in rows {
        source.push_str(&format!(
            "INSERT HYPERCELL LineItem({}) OVER BOUNDARY [LineItemRow({id})] DISCRETE {{ l_id: {} }} CONTINUOUS [1.0, 0.0, 0.0, 0.0];\n",
            5000 + id,
            5000 + id
        ));
    }
    source.push_str(TQL_QUERY);
    source.push('\n');
    source
}

fn float(value: &Value) -> f64 {
    match value {
        Value::Float(v) => *v,
        Value::Int(v) => *v as f64,
        other => panic!("a numeric value is required, found {other:?}"),
    }
}

#[test]
fn sum_over_arithmetic_expression_matches_the_row_derived_value() {
    let rows: Vec<(u64, f64, f64)> = vec![
        (1, 100.0, 0.05),
        (2, 250.0, 0.10),
        (3, 40.0, 0.25),
    ];
    let expected: f64 = rows
        .iter()
        .map(|(_, price, discount)| price * (1.0 - discount))
        .sum();
    let output = execute_bulk(&lineitem_program(&rows))
        .expect("the exact TQL query must parse and execute");
    assert_eq!(output.columns, vec!["SUM(expr0)".to_string()]);
    assert_eq!(output.rows.len(), 1);
    let actual = float(&output.rows[0][0]);
    assert!((actual - expected).abs() < 1e-9, "got {actual}, expected {expected}");
    println!("observed_sum={actual} derived_sum={expected}");
}

#[test]
fn fiber_plan_lowers_the_exact_aggregate_expression_query() {
    let plan = FiberPlan::lower_source(TQL_QUERY)
        .expect("the exact TQL query must lower to a fiber plan");
    assert!(plan.has_scan());
    assert!(plan.phase_count() > 0);
    println!("fiber_plan={:?}", plan.explain());
}
