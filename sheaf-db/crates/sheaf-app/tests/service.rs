// Timestamp: 2026-12-05_12-23-57 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: affcfaaa6526cec441ec5f1b885c41d913da626e
//
// service.rs - tests for the framed request handler. The database accepts one
// language, the Topological Query Language (TQL). Every expected value is
// derived from the input rows of the program under test.

use sheaf_app::model::{Value, MAX_REQUEST_BYTES};
use sheaf_app::service::{Application, Response};
use sheaf_runtime::ingress::RequestHandler;

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n";

/// Input rows are (time, bucket, size). Cell id is 1000 + index.
const ROWS: [(u64, u64, u64); 3] = [(0, 0, 2), (60, 1, 3), (120, 2, 5)];

fn program() -> String {
    let mut source = String::from(DDL);
    for (index, (time, bucket, size)) in ROWS.iter().enumerate() {
        source.push_str(&format!(
            "INSERT HYPERCELL Tick({}) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: {time}, bucket: {bucket}, price: 10.0, size: {size} }} CONTINUOUS [1.0, 0.0];\n",
            1000 + index
        ));
    }
    source.push_str("MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, SUM(t.size) };");
    source
}

fn request(app: &Application, language: &str, query: &str) -> Response {
    let bytes =
        serde_json::to_vec(&serde_json::json!({"language": language, "query": query})).unwrap();
    serde_json::from_slice(&app.handle(&bytes)).unwrap()
}

#[test]
fn tql_requests_reach_the_executor_and_return_derived_rows() {
    let app = Application::new();
    let response = request(&app, "tql", &program());
    assert!(response.ok, "{:?}", response.error);
    let output = &response.results[0];
    assert_eq!(output.columns, ["t.bucket", "SUM(t.size)"]);

    // One row for each distinct bucket, in the order the rows arrive.
    let expected: Vec<(i64, i64)> =
        ROWS.iter().map(|(_, bucket, size)| (*bucket as i64, *size as i64)).collect();
    assert_eq!(output.rows.len(), expected.len());
    for (row, (bucket, sum)) in output.rows.iter().zip(expected) {
        assert_eq!(row[0], Value::Int(bucket));
        assert_eq!(row[1], Value::Int(sum));
    }
    assert_eq!(output.stats.candidate_rows, ROWS.len());
}

#[test]
fn a_language_other_than_tql_is_rejected_with_an_explicit_error() {
    let app = Application::new();
    for language in ["sql", "javascript", "TQL"] {
        let response = request(&app, language, "SELECT 1");
        assert!(!response.ok, "language {language} must not run");
        let error = response.error.unwrap_or_default();
        assert!(error.contains("tql"), "error must name tql: {error}");
    }
    // The same application still serves the one accepted language.
    assert!(request(&app, "tql", &program()).ok);
}

#[test]
fn invalid_json_returns_an_error_without_poisoning_the_service() {
    let app = Application::new();
    let malformed: Response = serde_json::from_slice(&app.handle(b"{")).unwrap();
    assert!(!malformed.ok);
    assert!(request(&app, "tql", &program()).ok);
}

#[test]
fn large_packets_fail_before_json_parsing() {
    let app = Application::new();
    let result: Response =
        serde_json::from_slice(&app.handle(&vec![b' '; MAX_REQUEST_BYTES + 1])).unwrap();
    assert!(!result.ok);
    assert!(result.error.unwrap().contains("byte limit"));
}

#[test]
fn an_invalid_program_leaves_the_application_available() {
    let app = Application::new();
    assert!(!request(&app, "tql", "MATCH HYPERCELL t: Missing;").ok);
    assert!(request(&app, "tql", &program()).ok);
}
