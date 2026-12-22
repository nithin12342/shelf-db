// Timestamp: 2026-12-22_14-49-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 8dd235a877948d67c167f0e955800f77f73dde9c
//
// speed_cmd.rs - the measured hardware floor and the theoretical scan speed.
// Every number is measured on this host. No number is a universal maximum.

use serde_json::{json, Value};
use sheaf_app::model::Value as TqlValue;
use sheaf_app::topological;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

const MIB: usize = 1024 * 1024;
const COPY_BUFFER_BYTES: usize = 48 * MIB;
const COPY_REPEATS: usize = 3;
const READ_CHUNK_BYTES: usize = MIB;
const FSYNC_WRITE_BYTES: usize = 4096;
const FSYNC_SAMPLES: usize = 10;
const SUM_TOLERANCE: f64 = 1e-2;

const BULK_DDL: &str = "DEFINE CELL TYPE BulkRow (dim: 0, discrete: { b_id: u64, b_order: u64, b_part: u64, b_quantity: f64, b_price: f64, b_return: string }, continuous: Float32[1]);\n\
DEFINE HYPERCELL TYPE Bulk (dim: 1, discrete: { }, continuous: Float32[1]);\n\
DEFINE MORPHISM BulkRowToBulk: BulkRow -> Bulk USING PROJECTION { } AND MATRIX [[1.0]];\n";

const BULK_QUERY: &str = "MATCH HYPERCELL b: Bulk OVER (r: BulkRow) \
SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) \
EMIT SECTION { SUM(r.b_price), SUM(r.b_quantity) };\n";

/// The frozen CSV that every measurement in this command reads.
fn data_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/verification_2026-12-21_08-48-39/data/bulk_lineitem.csv")
}

/// A unique temp path, so parallel test runs do not share a file.
fn temp_path(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "shelfdb_speed_{tag}_{}_{nanos}.tmp",
        std::process::id()
    ))
}

fn parse_rows(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(str::trim).collect())
        .collect()
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Repeat the real CSV bytes until the buffer holds exactly `len` bytes.
fn fill_from_csv(csv: &[u8], len: usize) -> Vec<u8> {
    let mut buffer = Vec::with_capacity(len);
    while buffer.len() < len {
        let take = (len - buffer.len()).min(csv.len());
        buffer.extend_from_slice(&csv[..take]);
    }
    buffer
}

fn round(value: f64, places: i32) -> f64 {
    let factor = 10f64.powi(places);
    (value * factor).round() / factor
}

/// Single-thread memcpy bandwidth over a 48 MiB buffer.
/// Returns (bytes, best nanoseconds). One byte per nanosecond is one GB/s.
fn measure_copy(csv: &[u8]) -> (u64, u64) {
    let source = fill_from_csv(csv, COPY_BUFFER_BYTES);
    let mut destination = vec![0u8; COPY_BUFFER_BYTES];
    let mut best_ns = u64::MAX;
    for _ in 0..COPY_REPEATS {
        let start = Instant::now();
        destination.copy_from_slice(&source);
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        std::hint::black_box(&destination);
        best_ns = best_ns.min(elapsed_ns);
    }
    (COPY_BUFFER_BYTES as u64, best_ns)
}

/// Sequential file read bandwidth: write the 48 MiB buffer, read it back in one pass,
/// then delete the temp file.
fn measure_file_read(csv: &[u8]) -> Result<(u64, u64), String> {
    let buffer = fill_from_csv(csv, COPY_BUFFER_BYTES);
    let path = temp_path("read");
    {
        let mut file = File::create(&path).map_err(|error| format!("create temp file: {error}"))?;
        file.write_all(&buffer)
            .map_err(|error| format!("write temp file: {error}"))?;
        file.sync_all()
            .map_err(|error| format!("sync temp file: {error}"))?;
    }
    let mut file = File::open(&path).map_err(|error| format!("open temp file: {error}"))?;
    let mut chunk = vec![0u8; READ_CHUNK_BYTES];
    let mut total: u64 = 0;
    let start = Instant::now();
    loop {
        let read = file
            .read(&mut chunk)
            .map_err(|error| format!("read temp file: {error}"))?;
        if read == 0 {
            break;
        }
        total += read as u64;
    }
    let elapsed_ns = start.elapsed().as_nanos() as u64;
    drop(file);
    std::fs::remove_file(&path).map_err(|error| format!("delete temp file: {error}"))?;
    Ok((total, elapsed_ns))
}

/// Durable fsync p50 latency over 10 writes of 4096 bytes with File::sync_all.
/// Returns (p50 nanoseconds, all samples in nanoseconds).
fn measure_fsync() -> Result<(u64, Vec<u64>), String> {
    let path = temp_path("fsync");
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&path)
        .map_err(|error| format!("create fsync file: {error}"))?;
    let payload = vec![0xA5u8; FSYNC_WRITE_BYTES];
    let mut samples = Vec::with_capacity(FSYNC_SAMPLES);
    for _ in 0..FSYNC_SAMPLES {
        file.seek(SeekFrom::Start(0))
            .map_err(|error| format!("seek fsync file: {error}"))?;
        let start = Instant::now();
        file.write_all(&payload)
            .map_err(|error| format!("write fsync file: {error}"))?;
        file.sync_all()
            .map_err(|error| format!("sync fsync file: {error}"))?;
        samples.push(start.elapsed().as_nanos() as u64);
    }
    drop(file);
    std::fs::remove_file(&path).map_err(|error| format!("delete fsync file: {error}"))?;
    samples.sort_unstable();
    let middle = samples.len() / 2;
    let p50 = if samples.len() % 2 == 1 {
        samples[middle] as f64
    } else {
        (samples[middle - 1] as f64 + samples[middle] as f64) / 2.0
    };
    Ok((p50 as u64, samples))
}

fn as_f64(value: &TqlValue) -> Result<f64, String> {
    match value {
        TqlValue::Float(number) => Ok(*number),
        TqlValue::Int(number) => Ok(*number as f64),
        other => Err(format!("expected a number, got {other:?}")),
    }
}

/// Run the production TQL aggregate over all 10000 real bulk rows.
/// Returns (measured nanoseconds, price sum, quantity sum, row count).
fn measure_query(rows: &[Vec<&str>]) -> Result<(u64, f64, f64, usize), String> {
    let mut source = String::from(BULK_DDL);
    for (index, row) in rows.iter().enumerate() {
        let id: u64 = row[0]
            .parse()
            .map_err(|error| format!("bulk id on row {index}: {error}"))?;
        source.push_str(&format!(
            "INSERT CELL BulkRow({}) DISCRETE {{ b_id: {id}, b_order: {}, b_part: {}, b_quantity: {}, b_price: {}, b_return: {} }} CONTINUOUS [{}];\n",
            1_000_000 + id,
            row[1],
            row[2],
            row[3],
            row[4],
            quote(row[5]),
            row[4]
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Bulk({}) OVER BOUNDARY [BulkRow({})] DISCRETE {{ }} CONTINUOUS [{}];\n",
            1_500_000 + id,
            1_000_000 + id,
            row[4]
        ));
    }
    source.push_str(BULK_QUERY);
    let start = Instant::now();
    let output = topological::execute_bulk(&source).map_err(|error| error.to_string())?;
    let measured_ns = start.elapsed().as_nanos() as u64;
    if output.rows.len() != 1 {
        return Err(format!(
            "the aggregate returned {} rows, expected 1",
            output.rows.len()
        ));
    }
    let price = as_f64(&output.rows[0][0])?;
    let quantity = as_f64(&output.rows[0][1])?;
    Ok((measured_ns, price, quantity, rows.len()))
}

fn csv_sum(rows: &[Vec<&str>], column: usize, name: &str) -> Result<f64, String> {
    let mut total = 0.0;
    for (index, row) in rows.iter().enumerate() {
        let field = row
            .get(column)
            .ok_or_else(|| format!("row {index} has no {name} column"))?;
        total += field
            .parse::<f64>()
            .map_err(|error| format!("row {index} {name}: {error}"))?;
    }
    Ok(total)
}

/// Measure the hardware floor on this host and the gap to the production scan.
pub fn run() -> Result<Value, String> {
    let csv_text = std::fs::read_to_string(data_path())
        .map_err(|error| format!("cannot read the frozen CSV: {error}"))?;
    let csv = csv_text.as_bytes();
    let rows = parse_rows(&csv_text);
    if rows.is_empty() {
        return Err("the frozen CSV has no rows".into());
    }

    let (copy_bytes, copy_ns) = measure_copy(csv);
    if copy_ns == 0 {
        return Err("the memcpy measurement returned zero nanoseconds".into());
    }
    let copy_bytes_per_ns = copy_bytes as f64 / copy_ns as f64;

    let (read_bytes, read_ns) = measure_file_read(csv)?;
    if read_ns == 0 {
        return Err("the file read measurement returned zero nanoseconds".into());
    }
    let read_bytes_per_ns = read_bytes as f64 / read_ns as f64;

    let (fsync_p50_ns, fsync_samples) = measure_fsync()?;

    let (measured_ns, query_price, query_quantity, bulk_rows) = measure_query(&rows)?;
    if measured_ns == 0 {
        return Err("the production query returned zero nanoseconds".into());
    }

    let csv_price = csv_sum(&rows, 4, "b_price")?;
    let csv_quantity = csv_sum(&rows, 3, "b_quantity")?;
    let query_matches_csv = (query_price - csv_price).abs() <= SUM_TOLERANCE
        && (query_quantity - csv_quantity).abs() <= SUM_TOLERANCE;

    let scanned_bytes = csv.len() as u64;
    let floor_ns = scanned_bytes as f64 / copy_bytes_per_ns;
    let gap_ratio = measured_ns as f64 / floor_ns;

    Ok(json!({
        "status": if query_matches_csv { "PASS" } else { "FAIL" },
        "copy_bandwidth_GBs": round(copy_bytes_per_ns, 3),
        "copy_bytes": copy_bytes,
        "copy_ns": copy_ns,
        "file_read_bandwidth_GBs": round(read_bytes_per_ns, 3),
        "file_read_bytes": read_bytes,
        "file_read_ns": read_ns,
        "fsync_p50_ns": fsync_p50_ns,
        "fsync_samples_ns": fsync_samples,
        "scanned_bytes": scanned_bytes,
        "scanned_bytes_basis": "bytes of the 10000-row bulk_lineitem.csv fixture read by the query",
        "floor_basis": "measured single-thread memcpy on this host",
        "floor_ns": round(floor_ns, 3),
        "measured_ns": measured_ns,
        "measured_basis": "production TQL execute_bulk of 10000 bulk inserts plus the SUM aggregate",
        "gap_ratio": round(gap_ratio, 3),
        "bulk_rows": bulk_rows,
        "query_price_sum": round(query_price, 3),
        "query_quantity_sum": round(query_quantity, 3),
        "csv_price_sum": round(csv_price, 3),
        "csv_quantity_sum": round(csv_quantity, 3),
        "query_matches_csv": query_matches_csv
    }))
}
