// Timestamp: 2026-12-21_09-16-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_ops_matrix_guards.rs - Phase 3 request guard cases through the production
// Application::handle and Application::execute boundaries. Each rejected
// request returns an explicit error message, and the valid Dataset E program
// still runs afterwards.

mod common;

use common::*;
use sheaf_app::model::MAX_REQUEST_BYTES;
use sheaf_app::service::{Application, Request, Response};
use sheaf_runtime::ingress::RequestHandler;

fn edge_rows() -> Vec<Vec<String>> {
    read_rows(&data_dir().join("edge_trade.csv"))
}

fn valid_edge_program() -> String {
    dataset_e_program()
        + "MATCH HYPERCELL e: Edge OVER (r: EdgeRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.e_id, r.e_name };\n"
}

fn assert_service_usable(app: &Application) {
    let output = app
        .execute(&Request {
            language: "tql".into(),
            query: valid_edge_program(),
        })
        .expect("valid request must still run after a rejected request");
    assert_eq!(output.len(), 1);
    let rows = edge_rows();
    assert_eq!(output[0].rows.len(), rows.len());
    for (got, src) in output[0].rows.iter().zip(&rows) {
        assert_eq!(int(&got[0]), src[0].parse::<i64>().unwrap());
        assert_eq!(text(&got[1]), src[1]);
    }
}

fn framed(language: &str, query: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({"language": language, "query": query})).unwrap()
}

fn reply(bytes: &[u8]) -> Response {
    let app = Application::new();
    let raw = app.handle(bytes);
    serde_json::from_slice(&raw).expect("handler returns a JSON response")
}

#[test]
fn guard_bad_json_returns_explicit_error_and_keeps_service_usable() {
    let response = reply(b"{not valid json");
    assert!(!response.ok);
    assert!(response.results.is_empty());
    assert!(
        response
            .error
            .as_deref()
            .is_some_and(|e| e.contains("key must be a string") && e.contains("line 1 column 2")),
        "{:?}",
        response.error
    );
    assert_service_usable(&Application::new());
}

#[test]
fn guard_wrong_language_returns_named_error_and_keeps_service_usable() {
    let app = Application::new();
    let response: Response =
        serde_json::from_slice(&app.handle(&framed("sql", &valid_edge_program()))).unwrap();
    assert!(!response.ok);
    let error = response.error.expect("wrong language error");
    assert!(error.contains("language must be tql, not 'sql'"), "{error}");
    assert_service_usable(&app);
}

#[test]
fn guard_oversized_packet_returns_named_error_and_keeps_service_usable() {
    let app = Application::new();
    let packet = vec![b' '; MAX_REQUEST_BYTES + 1];
    let response: Response = serde_json::from_slice(&app.handle(&packet)).unwrap();
    assert!(!response.ok);
    let error = response.error.expect("oversized packet error");
    assert!(error.contains("request exceeds byte limit"), "{error}");
    assert_service_usable(&app);
}

#[test]
fn guard_oversized_query_returns_named_error_and_keeps_service_usable() {
    let app = Application::new();
    let query = format!("{}x", " ".repeat(MAX_REQUEST_BYTES));
    let error = app
        .execute(&Request {
            language: "tql".into(),
            query,
        })
        .expect_err("oversized query must fail");
    assert!(error.contains("query exceeds request limit"), "{error}");
    assert_service_usable(&app);
}

#[test]
fn guard_unknown_type_returns_named_error_and_keeps_service_usable() {
    let app = Application::new();
    let query = "MATCH HYPERCELL h: Missing OVER (r: EdgeRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { r.e_id };\n";
    let response: Response =
        serde_json::from_slice(&app.handle(&framed("tql", query))).unwrap();
    assert!(!response.ok);
    let error = response.error.expect("unknown type error");
    assert!(error.contains("Missing") || error.contains("unknown type"), "{error}");
    assert_service_usable(&app);
}

#[test]
fn guard_non_ascii_source_returns_named_error_and_keeps_service_usable() {
    let app = Application::new();
    let query = format!(
        "{}INSERT CELL EdgeRow(1999999) DISCRETE {{ e_id: 999, e_name: \"caf\u{e9}\", e_balance: 1.0 }} CONTINUOUS [1.0];\nMATCH HYPERCELL e: Edge OVER (r: EdgeRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ r.e_id }};\n",
        EDGE_DDL
    );
    let error = app
        .execute(&Request {
            language: "tql".into(),
            query,
        })
        .expect_err("non-ASCII source must fail");
    assert!(error.contains("ASCII"), "{error}");
    assert_service_usable(&app);
}
