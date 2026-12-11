// Timestamp: 2026-12-01_19-53-00 +05:30
// tick_schema_validation.rs - validate Symbol, Tick, SymToTick DDL and MATCH HYPERCELL query.

use sheaf_query::ir::validator::validate_program;
use sheaf_query::syntax::{lexer::lex, parser::Parser};

#[test]
fn validates_tick_ddl_and_match_hypercell_program() {
    let source = r#"
DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[4]);
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, price: f64, size: u64 }, continuous: Float32[4]);
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> time } AND MATRIX [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
MATCH HYPERCELL t: Tick OVER (s: Symbol)
WHERE t.time >= 20261027090000 AND t.time < 20261027100000
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)
EMIT SECTION { t.price, t.size, SECTION_ENERGY };
"#;
    let tokens = lex(source).expect("TQL source must lex");
    let program = Parser::new(tokens).parse_program().expect("TQL program must parse");
    let errors = validate_program(&program);
    assert!(errors.is_empty(), "expected no validation errors, got: {:?}", errors);
}
