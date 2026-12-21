// Timestamp: 2026-12-21_11-07-34 +05:30
// Apache Kafka sequential access probe for the checklist module.
//
// This module reports the real state of an Apache Kafka sequential read path.
// It never fabricates a broker. A Pass result requires a live broker that
// answers the Kafka ApiVersions request on one configured bootstrap server.
// This host has no Apache Kafka broker, so the honest result is Blocked.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Outcome state for one checklist probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecklistStatus {
    /// A live broker answered the Kafka protocol probe.
    Pass,
    /// No broker was configured or no broker answered.
    Blocked,
}

/// Typed report for one Apache Kafka sequential access probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaPathReport {
    /// Pass or Blocked state of the probe.
    pub status: ChecklistStatus,
    /// Named cause when Blocked; None when Pass.
    pub cause: Option<String>,
    /// Bytes read from a live broker response; zero when Blocked.
    pub bytes_read: u64,
}

const CAUSE_NO_BROKER: &str = "no Apache Kafka broker configured";
const CAUSE_UNREACHABLE: &str = "Apache Kafka broker is not reachable";
const CONNECT_TIMEOUT_MS: u64 = 2_000;
const IO_TIMEOUT_MS: u64 = 2_000;
const API_KEY_API_VERSIONS: i16 = 18;
const API_VERSION: i16 = 0;
const CORRELATION_ID: i32 = 1;
const MAX_RESPONSE_BYTES: i32 = 1_048_576;

impl KafkaPathReport {
    /// Build a Blocked report with one named cause and no bytes read.
    fn blocked(cause: &str) -> Self {
        Self {
            status: ChecklistStatus::Blocked,
            cause: Some(cause.to_string()),
            bytes_read: 0,
        }
    }
}

/// Probe Apache Kafka sequential access through one bootstrap string.
///
/// A missing or blank bootstrap string yields Blocked with the cause
/// "no Apache Kafka broker configured".
/// A configured bootstrap with no reachable broker yields Blocked with the
/// cause "Apache Kafka broker is not reachable".
/// Only a broker that answers a valid Kafka ApiVersions response yields Pass.
pub fn probe_kafka_sequential_access(bootstrap: Option<&str>) -> KafkaPathReport {
    let bootstrap = match bootstrap {
        Some(value) if !value.trim().is_empty() => value.trim(),
        _ => return KafkaPathReport::blocked(CAUSE_NO_BROKER),
    };

    match probe_broker(bootstrap) {
        Ok(bytes_read) => KafkaPathReport {
            status: ChecklistStatus::Pass,
            cause: None,
            bytes_read,
        },
        Err(()) => KafkaPathReport::blocked(CAUSE_UNREACHABLE),
    }
}

/// Resolve the bootstrap string and try each address with a bounded timeout.
fn probe_broker(bootstrap: &str) -> Result<u64, ()> {
    let addresses = bootstrap.to_socket_addrs().map_err(|_| ())?;
    for address in addresses {
        let timeout = Duration::from_millis(CONNECT_TIMEOUT_MS);
        if let Ok(stream) = TcpStream::connect_timeout(&address, timeout) {
            return probe_api_versions(stream);
        }
    }
    Err(())
}

/// Send one Kafka ApiVersions v0 request and validate the response frame.
fn probe_api_versions(mut stream: TcpStream) -> Result<u64, ()> {
    let io_timeout = Some(Duration::from_millis(IO_TIMEOUT_MS));
    stream.set_read_timeout(io_timeout).map_err(|_| ())?;
    stream.set_write_timeout(io_timeout).map_err(|_| ())?;

    let request = api_versions_request();
    stream.write_all(&request).map_err(|_| ())?;
    stream.flush().map_err(|_| ())?;

    let size = read_i32(&mut stream)?;
    if size <= 0 || size > MAX_RESPONSE_BYTES {
        return Err(());
    }
    let mut body = vec![0u8; size as usize];
    stream.read_exact(&mut body).map_err(|_| ())?;

    let mut cursor = 0usize;
    if read_i32_slice(&body, &mut cursor)? != CORRELATION_ID {
        return Err(());
    }
    if read_i16_slice(&body, &mut cursor)? != 0 {
        return Err(());
    }
    let version_count = read_i32_slice(&body, &mut cursor)?;
    if version_count <= 0 {
        return Err(());
    }
    let remaining = body.len() - cursor;
    if (version_count as usize) * 6 > remaining {
        return Err(());
    }

    Ok(4 + size as u64)
}

/// Build one Kafka ApiVersions v0 request frame.
fn api_versions_request() -> Vec<u8> {
    let mut body = Vec::new();
    push_i16(&mut body, API_KEY_API_VERSIONS);
    push_i16(&mut body, API_VERSION);
    push_i32(&mut body, CORRELATION_ID);
    push_i16(&mut body, -1);

    let mut frame = Vec::new();
    push_i32(&mut frame, body.len() as i32);
    frame.extend_from_slice(&body);
    frame
}

fn push_i16(buffer: &mut Vec<u8>, value: i16) {
    buffer.extend_from_slice(&value.to_be_bytes());
}

fn push_i32(buffer: &mut Vec<u8>, value: i32) {
    buffer.extend_from_slice(&value.to_be_bytes());
}

fn read_i32(stream: &mut TcpStream) -> Result<i32, ()> {
    let mut bytes = [0u8; 4];
    stream.read_exact(&mut bytes).map_err(|_| ())?;
    Ok(i32::from_be_bytes(bytes))
}

fn read_i16_slice(buffer: &[u8], cursor: &mut usize) -> Result<i16, ()> {
    if *cursor + 2 > buffer.len() {
        return Err(());
    }
    let value = i16::from_be_bytes([buffer[*cursor], buffer[*cursor + 1]]);
    *cursor += 2;
    Ok(value)
}

fn read_i32_slice(buffer: &[u8], cursor: &mut usize) -> Result<i32, ()> {
    if *cursor + 4 > buffer.len() {
        return Err(());
    }
    let value = i32::from_be_bytes([
        buffer[*cursor],
        buffer[*cursor + 1],
        buffer[*cursor + 2],
        buffer[*cursor + 3],
    ]);
    *cursor += 4;
    Ok(value)
}
