// Timestamp: 2026-12-21_09-16-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_ops_matrix_solve_emit.rs - Phase 3 cases for SOLVE HARMONIC parameters and
// EMIT SECTION item kinds. Expected values come from the fixture CSV rows and
// the closed-form single-face harmonic solution.

mod common;

use common::*;

fn customer_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("customer.csv"))
}

fn payment_rows() -> Vec<Vec<String>> {
    read_rows(&data_dir().join("payment_rows.csv"))
}

fn lineitem_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("lineitem.csv"))
}

fn solve_customer(params: &str) -> Result<sheaf_app::model::QueryOutput, String> {
    run_trade(&format!(
        "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) SOLVE HARMONIC ({params}) EMIT SECTION {{ r.c_id, SECTION_ENERGY, COHOMOLOGY_STATE }};"
    ))
}

#[test]
fn solve_zero_regularization_and_one_iteration_returns_zero_energy() {
    let output =
        solve_customer("REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0")
            .expect("valid solve variant A");
    assert_eq!(output.rows.len(), 100);
    for row in &output.rows {
        assert!((float(&row[1]) - 0.0).abs() < 1e-6, "energy {}", float(&row[1]));
        assert_eq!(text(&row[2]), "UNBOUNDED");
    }
}

#[test]
fn solve_regularization_half_matches_closed_form_energy() {
    let rows = customer_rows();
    let lambda = 0.5f64;
    let output = solve_customer("REGULARIZATION: 0.5, MAX_ITERATIONS: 64, ENERGY_THRESHOLD: 1.0")
        .expect("valid solve variant B");
    assert_eq!(output.rows.len(), rows.len());
    for (row, src) in output.rows.iter().zip(&rows) {
        let balance = src[3].parse::<f64>().unwrap();
        let expected = (lambda * balance / (1.0 + lambda)).powi(2);
        let energy = float(&row[1]);
        assert!(
            (energy - expected).abs() <= 1e-5 * (1.0 + expected.abs()),
            "energy {energy} vs {expected}"
        );
        let label = if energy < 1.0 { "HARMONIC_BOUNDED" } else { "UNBOUNDED" };
        assert_eq!(text(&row[2]), label);
    }
}

#[test]
fn solve_small_regularization_and_max_iterations_matches_closed_form() {
    let rows = customer_rows();
    let lambda = 0.0001f64;
    let output = solve_customer(
        "REGULARIZATION: 0.0001, MAX_ITERATIONS: 512, ENERGY_THRESHOLD: 0.005",
    )
    .expect("valid solve variant C");
    assert_eq!(output.rows.len(), rows.len());
    for (row, src) in output.rows.iter().zip(&rows) {
        let balance = src[3].parse::<f64>().unwrap();
        let expected = (lambda * balance / (1.0 + lambda)).powi(2);
        let energy = float(&row[1]);
        assert!((energy - expected).abs() < 1e-5, "energy {energy} vs {expected}");
        let label = if energy < 0.005 { "HARMONIC_BOUNDED" } else { "UNBOUNDED" };
        assert_eq!(text(&row[2]), label);
    }
}

#[test]
fn solve_negative_regularization_returns_named_error() {
    let error = solve_customer("REGULARIZATION: -0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005")
        .expect_err("negative regularization must fail");
    assert!(error.contains("SOLVE params must be non-negative"), "{error}");
}

#[test]
fn solve_negative_threshold_and_nonfinite_literal_return_errors() {
    let error =
        solve_customer("REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: -0.005")
            .expect_err("negative threshold must fail");
    assert!(error.contains("SOLVE params must be non-negative"), "{error}");
    let huge = format!("{}.0", "9".repeat(400));
    let error = solve_customer(&format!(
        "REGULARIZATION: {huge}, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005"
    ))
    .expect_err("nonfinite literal must fail");
    assert!(error.contains("nonfinite literal") || error.contains("bad float"), "{error}");
}

#[test]
fn solve_iteration_bounds_and_missing_parameter_return_errors() {
    let low = solve_customer("REGULARIZATION: 0.01, MAX_ITERATIONS: 0, ENERGY_THRESHOLD: 0.005")
        .expect_err("zero iterations must fail");
    assert!(low.contains("MAX_ITERATIONS must be an integer in 1..512"), "{low}");
    let high = solve_customer("REGULARIZATION: 0.01, MAX_ITERATIONS: 513, ENERGY_THRESHOLD: 0.005")
        .expect_err("513 iterations must fail");
    assert!(high.contains("MAX_ITERATIONS must be an integer in 1..512"), "{high}");
    let missing = solve_customer("REGULARIZATION: 0.01, MAX_ITERATIONS: 8")
        .expect_err("missing threshold must fail");
    assert!(missing.contains("all three SOLVE params"), "{missing}");
}

#[test]
fn emit_plain_fields_keep_declared_column_names_and_values() {
    let rows = customer_rows();
    let output = customer_query("", "r.c_id, r.c_segment, r.c_balance").expect("plain emit");
    assert_eq!(columns(&output), vec!["r.c_id", "r.c_segment", "r.c_balance"]);
    for (got, src) in output.rows.iter().zip(&rows) {
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        assert_eq!(text(&got[1]), src[2]);
        assert!((float(&got[2]) - src[3].parse::<f64>().unwrap()).abs() < 1e-6);
    }
}

#[test]
fn emit_arithmetic_expression_matches_independent_product() {
    let rows = lineitem_rows();
    let output = lineitem_sql("", "r.l_id, r.l_price * r.l_quantity", " ORDER BY r.l_id ASC")
        .expect("product emit");
    assert_eq!(columns(&output), vec!["r.l_id", "expr0"]);
    assert_eq!(output.rows.len(), rows.len());
    for (got, src) in output.rows.iter().zip(&rows) {
        let expected = src[4].parse::<f64>().unwrap() * src[3].parse::<f64>().unwrap();
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        assert!((float(&got[1]) - expected).abs() < 1e-4, "{} vs {expected}", float(&got[1]));
    }
}

#[test]
fn emit_subtraction_and_division_expression_matches_independent_value() {
    let rows = read_rows(&clean_a_dir().join("orders.csv"));
    let output = run_trade(
        "MATCH HYPERCELL h: Order OVER (r: OrderRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.o_id, r.o_total / 2.0 - 500.0 } ORDER BY r.o_id ASC;",
    )
    .expect("arithmetic emit");
    assert_eq!(columns(&output), vec!["r.o_id", "expr0"]);
    for (got, src) in output.rows.iter().zip(&rows) {
        let expected = src[3].parse::<f64>().unwrap() / 2.0 - 500.0;
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        assert!((float(&got[1]) - expected).abs() < 1e-4);
    }
}

#[test]
fn emit_comparison_expression_returns_boolean_values() {
    let rows = customer_rows();
    let output = customer_query("", "r.c_id, r.c_balance >= 5000.0").expect("comparison emit");
    assert_eq!(columns(&output), vec!["r.c_id", "expr0"]);
    for (got, src) in output.rows.iter().zip(&rows) {
        let expected = src[3].parse::<f64>().unwrap() >= 5000.0;
        assert_eq!(boolean(&got[1]), expected);
    }
}

#[test]
fn emit_section_energy_matches_single_face_closed_form() {
    let rows = customer_rows();
    let lambda = 0.01f64;
    let output = solve_customer("REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005")
        .expect("energy emit");
    assert_eq!(columns(&output), vec!["r.c_id", "SECTION_ENERGY", "COHOMOLOGY_STATE"]);
    for (got, src) in output.rows.iter().zip(&rows) {
        let balance = src[3].parse::<f64>().unwrap();
        let expected = (lambda * balance / (1.0 + lambda)).powi(2);
        let energy = float(&got[1]);
        assert!((energy - expected).abs() < 0.02, "energy {energy} vs {expected}");
        let label = if energy < 0.005 { "HARMONIC_BOUNDED" } else { "UNBOUNDED" };
        assert_eq!(text(&got[2]), label);
    }
}

#[test]
fn emit_cohomology_state_label_follows_the_energy_threshold() {
    let output = run_trade(
        "MATCH HYPERCELL c: Customer OVER (r: CustomerRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.c_id, COHOMOLOGY_STATE };",
    )
    .expect("state emit");
    assert_eq!(columns(&output), vec!["r.c_id", "COHOMOLOGY_STATE"]);
    assert_eq!(output.rows.len(), 100);
    let mut bounded = 0usize;
    for row in &output.rows {
        let label = text(&row[1]);
        if label == "HARMONIC_BOUNDED" {
            bounded += 1;
        } else {
            assert_eq!(label, "UNBOUNDED");
        }
    }
    let lambda = 0.01f64;
    let expected_bounded = customer_rows()
        .iter()
        .filter(|src| {
            let balance = src[3].parse::<f64>().unwrap();
            (lambda * balance / (1.0 + lambda)).powi(2) < 0.005
        })
        .count();
    assert_eq!(bounded, expected_bounded);
}

#[test]
fn emit_memo_field_keeps_null_for_empty_memo_rows() {
    let rows = payment_rows();
    let output = payment_query("", "p.tx_id, p.memo").expect("memo emit");
    assert_eq!(output.rows.len(), rows.len());
    let mut nulls = 0usize;
    for (got, src) in output.rows.iter().zip(&rows) {
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        if src[7].is_empty() {
            assert!(is_null(&got[1]));
            nulls += 1;
        } else {
            assert_eq!(text(&got[1]), src[7]);
        }
    }
    let frozen = expected();
    assert_eq!(
        nulls as i64,
        frozen["expected"]["dataset_b"]["payment_memo_empty"].as_i64().unwrap()
    );
}

#[test]
fn emit_mixed_fields_expression_and_solve_items() {
    let rows = payment_rows();
    let output = run_payment(
        "MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { p.tx_id, p.risk + p.risk, SECTION_ENERGY, COHOMOLOGY_STATE };",
    )
    .expect("mixed emit");
    assert_eq!(
        columns(&output),
        vec!["p.tx_id", "expr0", "SECTION_ENERGY", "COHOMOLOGY_STATE"]
    );
    assert_eq!(output.rows.len(), rows.len());
    for (got, src) in output.rows.iter().zip(&rows) {
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        let risk = src[5].parse::<i64>().unwrap();
        assert_eq!(int(&got[1]), risk * 2);
        let energy = float(&got[2]);
        assert!(energy.is_finite() && energy >= 0.0);
        let label = text(&got[3]);
        let expected = if energy < 0.005 { "HARMONIC_BOUNDED" } else { "UNBOUNDED" };
        assert_eq!(label, expected, "energy {energy}");
    }
}
