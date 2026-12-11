// Timestamp: 2026-12-05_12-23-57 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: affcfaaa6526cec441ec5f1b885c41d913da626e
//
// network.rs - framed JSON transport tests for the Topological Query Language
// (TQL). The tests use standard sockets and the production accept loop. There
// is no PostgreSQL wire test because that server is removed.

#[path = "../src/server.rs"]
mod server;

use sheaf_app::{model, service};
use service::{Application, Request, Response};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n";

/// Input rows are (time, bucket, size). Cell id is 1000 + index.
fn program() -> String {
    let mut source = String::from(DDL);
    for (index, (time, bucket, size)) in [(0u64, 0u64, 1u64), (60, 1, 2)].iter().enumerate() {
        source.push_str(&format!(
            "INSERT HYPERCELL Tick({}) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: {time}, bucket: {bucket}, price: 10.0, size: {size} }} CONTINUOUS [1.0, 0.0];\n",
            1000 + index
        ));
    }
    source.push_str("MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.time, t.size };");
    source
}

fn start(connections: usize) -> (SocketAddr, JoinHandle<()>) {
    let listener = server::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let address = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        let application = Application::new();
        let options = server::ServerOptions { connections: Some(connections), timeout: Duration::from_secs(2) };
        server::serve(listener, &application, options).unwrap();
    });
    (address, handle)
}

fn connect(address: SocketAddr) -> TcpStream {
    let stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    stream.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
    stream
}

fn framed(stream: &mut TcpStream, language: &str, query: &str) -> Response {
    let bytes =
        serde_json::to_vec(&Request { language: language.into(), query: query.into() }).unwrap();
    let header = u32::try_from(bytes.len()).unwrap().to_le_bytes();
    // Separate header writes exercise partial transport delivery.
    for byte in header {
        stream.write_all(&[byte]).unwrap();
    }
    stream.write_all(&bytes).unwrap();
    let mut header = [0u8; 4];
    stream.read_exact(&mut header).unwrap();
    let length = u32::from_le_bytes(header) as usize;
    assert!(length <= 4 * 1024 * 1024);
    let mut bytes = vec![0u8; length];
    stream.read_exact(&mut bytes).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn framed_tql_roundtrip_holds_derived_rows_and_plan_statistics() {
    let (address, handle) = start(1);
    let mut stream = connect(address);
    let response = framed(&mut stream, "tql", &program());
    assert!(response.ok, "{:?}", response.error);
    let output = &response.results[0];
    assert_eq!(output.columns, ["t.time", "t.size"]);
    // The two inserted rows keep scan order.
    assert_eq!(output.rows.len(), 2);
    assert_eq!(output.rows[0][0].text(), "0");
    assert_eq!(output.rows[1][0].text(), "60");
    assert_eq!(output.rows[0][1].text(), "1");
    assert_eq!(output.rows[1][1].text(), "2");
    assert_eq!(output.stats.scanned_rows, 2);
    assert_eq!(output.tql.as_deref(), Some(program().as_str()));
    handle.join().unwrap();
}

#[test]
fn a_connection_serves_repeated_requests() {
    let (address, handle) = start(1);
    let mut stream = connect(address);
    for _ in 0..3 {
        let response = framed(&mut stream, "tql", &program());
        assert!(response.ok, "{:?}", response.error);
        assert_eq!(response.results[0].rows.len(), 2);
    }
    handle.join().unwrap();
}

#[test]
fn a_wrong_language_is_rejected_and_the_connection_stays_usable() {
    let (address, handle) = start(1);
    let mut stream = connect(address);
    let refused = framed(&mut stream, "sql", "SELECT 1");
    assert!(!refused.ok);
    assert!(refused.error.unwrap_or_default().contains("tql"));
    assert!(framed(&mut stream, "tql", &program()).ok);
    handle.join().unwrap();
}

#[test]
fn malformed_json_is_rejected_and_the_connection_stays_usable() {
    let (address, handle) = start(1);
    let mut stream = connect(address);
    let body = b"{";
    let header = u32::try_from(body.len()).unwrap().to_le_bytes();
    stream.write_all(&header).unwrap();
    stream.write_all(body).unwrap();
    let mut response_header = [0u8; 4];
    stream.read_exact(&mut response_header).unwrap();
    let length = u32::from_le_bytes(response_header) as usize;
    let mut response = vec![0u8; length];
    stream.read_exact(&mut response).unwrap();
    let refused: Response = serde_json::from_slice(&response).unwrap();
    assert!(!refused.ok);
    assert!(framed(&mut stream, "tql", &program()).ok);
    handle.join().unwrap();
}

#[test]
fn an_oversized_request_header_is_refused_before_allocation() {
    let (address, handle) = start(1);
    let mut stream = connect(address);
    let length = u32::try_from(model::MAX_REQUEST_BYTES + 1).unwrap().to_le_bytes();
    stream.write_all(&length).unwrap();
    let mut buffer = [0u8; 1];
    let read = stream.read(&mut buffer).unwrap_or(0);
    assert_eq!(read, 0, "the server must close the connection");
    handle.join().unwrap();
}

#[test]
fn only_a_loopback_address_is_accepted() {
    assert!(server::bind("127.0.0.1:0".parse().unwrap()).is_ok());
    let error = server::bind("0.0.0.0:0".parse().unwrap()).unwrap_err();
    assert!(error.to_string().contains("loopback"));
    let error = server::bind("192.0.2.1:0".parse().unwrap()).unwrap_err();
    assert!(error.to_string().contains("loopback"));
}
