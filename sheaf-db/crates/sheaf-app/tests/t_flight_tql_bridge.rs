// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_flight_tql_bridge.rs - Flight tickets route to the production TQL engine
// (F31). The expected rows come from the production execute output.

#![cfg(feature = "flight")]
#![allow(clippy::result_large_err)]

use arrow::array::StringArray;
use arrow_flight::decode::{DecodedPayload, FlightDataDecoder};
use arrow_flight::error::FlightError;
use arrow_flight::flight_service_client::FlightServiceClient;
use arrow_flight::Ticket;
use futures::StreamExt;
use sheaf_app::flight::tql_bridge;
use sheaf_app::flight::{serve, RowStore};
use sheaf_app::topological::execute;

const PROGRAM: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n\
INSERT HYPERCELL Tick(1000) OVER BOUNDARY [Symbol(1)] DISCRETE { time: 60, bucket: 0, price: 10.0, size: 4 } CONTINUOUS [1.0, 0.0];\n\
MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.time, t.size };";

fn expected() -> Vec<String> {
    let output = execute(PROGRAM).expect("production TQL execute");
    output
        .rows
        .iter()
        .map(|row| row.iter().map(|value| value.text()).collect::<Vec<_>>().join("|"))
        .collect()
}

async fn fetch(client: &mut FlightServiceClient<tonic::transport::Channel>, ticket: String) -> Vec<String> {
    let reply = client.do_get(Ticket { ticket: ticket.into() }).await.expect("do_get");
    let incoming = reply.into_inner().map(|item| {
        item.map_err(|error| FlightError::DecodeError(format!("transport: {error}")))
    });
    let mut decoder = FlightDataDecoder::new(incoming);
    let mut rows = Vec::new();
    while let Some(item) = decoder.next().await {
        let decoded = item.expect("decode");
        if let DecodedPayload::RecordBatch(record) = decoded.payload {
            let column = record
                .column(0)
                .as_any()
                .downcast_ref::<StringArray>()
                .expect("string column");
            rows.extend(column.iter().flatten().map(str::to_owned));
        }
    }
    rows
}

#[tokio::test]
async fn a_tql_ticket_executes_on_the_production_bridge() {
    let expected = expected();
    let ticket = tql_bridge::ticket_for(PROGRAM);
    assert_eq!(tql_bridge::rows_for_ticket(&ticket).expect("bridge rows"), expected);

    let probe = std::net::TcpListener::bind("127.0.0.1:0").expect("probe");
    let address = probe.local_addr().expect("address");
    drop(probe);
    let server = tokio::spawn(serve(address, RowStore::new()));
    let mut client = None;
    for _ in 0..50 {
        match FlightServiceClient::connect(format!("http://{address}")).await {
            Ok(connected) => {
                client = Some(connected);
                break;
            }
            Err(_) => tokio::time::sleep(std::time::Duration::from_millis(20)).await,
        }
    }
    let mut client = client.expect("flight server did not start");
    assert_eq!(fetch(&mut client, ticket).await, expected);
    server.abort();
}

#[test]
fn a_plain_ticket_is_not_treated_as_a_tql_program() {
    let error = tql_bridge::rows_for_ticket("names").expect_err("plain ticket must not run");
    assert!(error.contains("does not carry a TQL program"), "{error}");
    let bad = tql_bridge::rows_for_ticket(&tql_bridge::ticket_for("NOT TQL")).expect_err("bad TQL must fail");
    assert!(!bad.is_empty());
}
