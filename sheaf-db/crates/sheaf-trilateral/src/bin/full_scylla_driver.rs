// 2026-12-20_17-12-18
// Full ScyllaDB wide-column point/range comparison against ShelfDB.
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Provenance commit at task start: 360e3d9002ede38dfb36f6f41655273de0504add
// Container and evidence pattern: crates/sheaf-trilateral/src/bin/full_postgres_driver.rs
// ShelfDB structure: docs/reports/TQL_EQUIVALENT_CORPUS_FOR_TRILATERAL_BENCHMARK_2026-11-29_16-09-39.md
// Set D, D-POINT and D-RANGE, with WideRow over PartitionKey.

#[path = "full_scylla_driver/platform.rs"]
mod platform;

use chrono::Local;
use platform::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone)]
struct DataInfo {
    wide_csv: PathBuf,
    rows: usize,
    partition: String,
    low: i64,
    high: i64,
    point_rows: usize,
    range_rows: usize,
    point_data: Vec<(i64, String)>,
    range_data: Vec<(i64, String)>,
}

fn prepare_data(raw: &Path, out: &Path, shelf_rows: usize) -> Result<DataInfo, String> {
    let file = File::open(raw).map_err(|e| format!("cannot open {}: {e}", raw.display()))?;
    let mut groups: BTreeMap<String, Vec<(i64, String)>> = BTreeMap::new();
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line = line.map_err(|e| format!("bad CSV line {}: {e}", index + 2))?;
        if index == 0 {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() < 4 {
            continue;
        }
        let clustering: i64 = fields[1]
            .trim()
            .parse()
            .map_err(|_| format!("bad TransactionID on line {}", index + 2))?;
        let value = format!("amt={}|fraud={}", fields[2].trim(), fields[3].trim());
        groups
            .entry(format!("product:{}", fields[0].trim()))
            .or_default()
            .push((clustering, value));
    }
    let (partition, chosen) = groups
        .iter()
        .min_by_key(|(name, rows)| (rows.len(), (*name).clone()))
        .map(|(name, rows)| (name.clone(), rows.clone()))
        .ok_or("empty source CSV")?;
    let first = chosen.first().map(|v| v.0).ok_or("empty partition")?;
    let last = chosen.last().map(|v| v.0).ok_or("empty partition")?;
    let span = last - first;
    let low = first + span / 4;
    let high = first + span / 2;
    let range_rows = chosen
        .iter()
        .filter(|(id, _)| *id >= low && *id < high)
        .count();
    let wide_csv = out.join("wide_rows.csv");
    let mut writer = std::io::BufWriter::new(
        File::create(&wide_csv).map_err(|e| format!("cannot write wide CSV: {e}"))?,
    );
    let mut rows = 0usize;
    for (name, values) in &groups {
        for (id, value) in values {
            writeln!(writer, "{name},{id},{value}")
                .map_err(|e| format!("cannot write wide row: {e}"))?;
            rows += 1;
        }
    }
    writer.flush().map_err(|e| format!("cannot flush wide CSV: {e}"))?;
    let mut range_data: Vec<_> = chosen
        .iter()
        .filter(|(id, _)| *id >= low && *id < high)
        .take(shelf_rows / 2)
        .cloned()
        .collect();
    let mut outside: Vec<_> = chosen
        .iter()
        .filter(|(id, _)| !(*id >= low && *id < high))
        .take(shelf_rows - range_data.len())
        .cloned()
        .collect();
    range_data.append(&mut outside);
    let point_data = chosen.iter().take(shelf_rows).cloned().collect();
    let point_rows = chosen.len();
    Ok(DataInfo {
        wide_csv,
        rows,
        partition,
        low,
        high,
        point_rows,
        range_rows,
        point_data,
        range_data,
    })
}

fn cql(name: &str, statement: &str) -> Result<String, String> {
    let (ok, text) = podman(
        &["exec", name, "cqlsh", "--request-timeout=60", "-e", statement],
        None,
    )?;
    if ok {
        Ok(text)
    } else {
        Err(format!("cql failed: {}", text.trim()))
    }
}

fn start_container(name: &str) -> Result<(), String> {
    let args = [
        "run", "-d", "--name", name, "--cpus", "2", "--memory", "4g",
        "-p", PORT, IMAGE, "--smp", "2", "--memory", SEASTAR_MEMORY,
    ];
    let (ok, text) = podman(&args, None)?;
    if !ok {
        return Err(format!("container start failed: {}", text.trim()));
    }
    for _ in 0..180 {
        let ready = cql(name, "SELECT release_version FROM system.local;").is_ok();
        if ready {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err("container did not become ready".into())
}

fn load_data(name: &str, info: &DataInfo) -> Result<(), String> {
    let keyspace = format!(
        "CREATE KEYSPACE IF NOT EXISTS {KEYSPACE} WITH replication = {{'class':'NetworkTopologyStrategy','datacenter1':1}};"
    );
    cql(name, &keyspace).map_err(|e| format!("keyspace failed: {e}"))?;
    let table = format!(
        "CREATE TABLE IF NOT EXISTS {KEYSPACE}.{TABLE} (partition text, clustering int, value text, PRIMARY KEY (partition, clustering));"
    );
    cql(name, &table).map_err(|e| format!("table failed: {e}"))?;
    let (ok, text) = podman(
        &["exec", "-i", name, "sh", "-c", "cat > /tmp/wide_rows.csv"],
        Some(&info.wide_csv),
    )?;
    if !ok {
        return Err(format!("CSV copy failed: {}", text.trim()));
    }
    let copy = format!(
        "COPY {KEYSPACE}.{TABLE} (partition, clustering, value) FROM '/tmp/wide_rows.csv' WITH HEADER=false;"
    );
    let (_, text) = podman(
        &["exec", name, "cqlsh", "--request-timeout=60", "-e", &copy],
        None,
    )?;
    if text.contains("skipped") && !text.contains("0 skipped") {
        return Err(format!("COPY skipped rows: {}", text.trim()));
    }
    let count_cql = format!("SELECT COUNT(*) FROM {KEYSPACE}.{TABLE};");
    let text = cql(name, &count_cql)?;
    match count_from_cql(&text) {
        Some(count) if count as usize == info.rows => Ok(()),
        Some(count) => Err(format!("row count {count} is not the expected {}", info.rows)),
        None => Err(format!("no row count in cqlsh output: {}", text.trim())),
    }
}

fn run_cql(name: &str, cql_text: &str, passes: usize, expected: usize) -> Value {
    let mut measured = Vec::new();
    let mut last_output = String::new();
    for _ in 0..passes {
        let started = Instant::now();
        let result = podman(
            &["exec", name, "cqlsh", "--request-timeout=60", "-e", cql_text],
            None,
        );
        let elapsed = started.elapsed().as_secs_f64() * 1_000_000.0;
        match result {
            Ok((true, text)) => {
                if text.contains("InvalidRequest") || text.contains("Connection error") {
                    return json!({"status":"unsupported","cause":text.trim()});
                }
                last_output = text.trim().chars().take(300).collect();
                measured.push(elapsed);
            }
            Ok((false, text)) => return json!({"status":"unsupported","cause":text.trim()}),
            Err(error) => return json!({"status":"unsupported","cause":error}),
        }
    }
    json!({
        "status": "measured",
        "engine": "scylladb",
        "source": "native cqlsh on scylladb/scylla:latest",
        "measurement": "client-side wall time including wsl, systemd-run, podman, and cqlsh startup",
        "cql": cql_text,
        "expected_rows": expected,
        "elapsed_us_each": measured,
        "median_us": median_us(&measured),
        "output_excerpt": last_output,
    })
}

fn tql_program(kind: &str, info: &DataInfo, rows: &[(i64, String)], limit: usize) -> String {
    let mut text = String::new();
    text.push_str("DEFINE CELL TYPE PartitionKey (dim: 0, discrete: { partition: string }, continuous: Float32[2]);\n");
    text.push_str("DEFINE HYPERCELL TYPE WideRow (dim: 2, discrete: { partition: string, clustering: u64, value: string }, continuous: Float32[2]);\n");
    text.push_str("DEFINE MORPHISM KeyToWideRow: PartitionKey -> WideRow USING PROJECTION { partition -> partition } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n");
    text.push_str(&format!(
        "INSERT CELL PartitionKey(1) DISCRETE {{ partition: \"{}\" }} CONTINUOUS [1.0, 0.0];\n",
        info.partition
    ));
    for (index, (id, value)) in rows.iter().take(limit).enumerate() {
        text.push_str(&format!(
            "INSERT HYPERCELL WideRow({}) OVER BOUNDARY [PartitionKey(1)] DISCRETE {{ partition: \"{}\", clustering: {}, value: \"{}\" }} CONTINUOUS [1.0, 0.0];\n",
            1000 + index, info.partition, id, value
        ));
    }
    let where_clause = if kind == "range" {
        format!(
            " WHERE r.partition == \"{}\" AND r.clustering >= {} AND r.clustering < {}",
            info.partition, info.low, info.high
        )
    } else {
        format!(" WHERE r.partition == \"{}\"", info.partition)
    };
    text.push_str(&format!(
        "MATCH HYPERCELL r: WideRow OVER (p: PartitionKey){} SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ r.clustering, r.value, SECTION_ENERGY }};\n",
        where_clause
    ));
    text
}

fn backend_of(document: &Value, record: &Value) -> String {
    if let Some(value) = document.get("backend").and_then(Value::as_str) {
        return value.to_string();
    }
    let plan: Vec<&str> = record
        .get("plan")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    for (needle, name) in [
        ("native c++", "cpp23"),
        ("zig", "zig"),
        ("c11", "c11"),
        ("rust", "rust-fallback"),
    ] {
        if plan.iter().any(|line| line.to_ascii_lowercase().contains(needle)) {
            return name.into();
        }
    }
    "unknown".into()
}

fn run_shelf(
    app: &Path,
    out: &Path,
    kind: &str,
    program: &str,
    passes: usize,
    expected: usize,
) -> Value {
    let path = out.join(format!("wide_{}_{}.tql", kind, Local::now().format("%H%M%S%f")));
    if let Err(error) = fs::write(&path, program) {
        return json!({"status":"unsupported","cause":format!("cannot write program: {error}")});
    }
    let program_text = path.to_string_lossy().into_owned();
    let mut measured = Vec::new();
    let mut backend = "unknown".to_string();
    let mut output_rows = 0usize;
    for _ in 0..passes {
        let output = match Command::new(app).args(["tql-file", &program_text]).output() {
            Ok(output) => output,
            Err(error) => return json!({"status":"unsupported","cause":error.to_string()}),
        };
        if !output.status.success() {
            return json!({"status":"unsupported","cause":String::from_utf8_lossy(&output.stderr).trim().to_string()});
        }
        let document: Value = match serde_json::from_slice(&output.stdout) {
            Ok(document) => document,
            Err(error) => return json!({"status":"unsupported","cause":format!("bad app JSON: {error}")}),
        };
        if document.get("ok") != Some(&json!(true)) {
            return json!({"status":"unsupported","cause":document.to_string()});
        }
        let record = document.get("results").and_then(|v| v.get(0)).cloned().unwrap_or(json!({}));
        let stats = record.get("stats").cloned().unwrap_or(json!({}));
        measured.push(stats.get("elapsed_us").and_then(Value::as_f64).unwrap_or(0.0));
        output_rows = stats.get("output_rows").and_then(Value::as_u64).unwrap_or(0) as usize;
        backend = backend_of(&document, &record);
    }
    json!({
        "status": "measured",
        "engine": "shelfb",
        "source": backend,
        "workload": kind,
        "program": program_text,
        "expected_rows": expected,
        "output_rows": output_rows,
        "elapsed_us_each": measured,
        "median_us": median_us(&measured),
    })
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("full_scylla_driver: {error}");
            std::process::exit(2);
        }
    };
    if !args.raw_csv.exists() || !args.shelf_app.exists() {
        eprintln!("full_scylla_driver: missing input or binary");
        std::process::exit(2);
    }
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("full_scylla_driver: {error}");
        std::process::exit(2);
    }
    let start = stamp();
    let name = format!(
        "shelfb_scylla_{}_{}",
        Local::now().format("%H%M%S"),
        std::process::id()
    );
    let mut cause = None;
    let mut info = None;
    let mut point = json!({});
    let mut range = json!({});
    let mut shelf_point = json!({});
    let mut shelf_range = json!({});
    match prepare_data(&args.raw_csv, &args.out, args.shelf_rows)
        .and_then(|data| start_container(&name).map(|_| data))
        .and_then(|data| load_data(&name, &data).map(|_| data))
    {
        Ok(data) => {
            let point_cql = format!(
                "SELECT clustering, value FROM {KEYSPACE}.{TABLE} WHERE partition = '{}';",
                data.partition
            );
            let range_cql = format!(
                "SELECT clustering, value FROM {KEYSPACE}.{TABLE} WHERE partition = '{}' AND clustering >= {} AND clustering < {};",
                data.partition, data.low, data.high
            );
            point = run_cql(&name, &point_cql, args.passes, data.point_rows);
            range = run_cql(&name, &range_cql, args.passes, data.range_rows);
            let point_program = tql_program("point", &data, &data.point_data, args.shelf_rows);
            let range_program = tql_program("range", &data, &data.range_data, args.shelf_rows);
            let point_expected = data.point_data.len();
            let range_expected = data
                .range_data
                .iter()
                .filter(|(id, _)| *id >= data.low && *id < data.high)
                .count();
            shelf_point = run_shelf(
                &args.shelf_app,
                &args.out,
                "point",
                &point_program,
                args.passes,
                point_expected,
            );
            shelf_range = run_shelf(
                &args.shelf_app,
                &args.out,
                "range",
                &range_program,
                args.passes,
                range_expected,
            );
            info = Some(data);
        }
        Err(error) => cause = Some(error),
    }
    let _ = podman(&["rm", "-f", &name], None);
    let status = if cause.is_none() { "measured" } else { "unsupported" };
    let document = json!({
        "pair": "ScyllaDB wide-column point and clustering range versus ShelfDB",
        "status": status,
        "cause": cause,
        "dataset": "datasets_parquet/ieee_fraud/train_transaction.parquet, first 100000 rows",
        "shelfdb_structure": "Set D D-POINT and D-RANGE: WideRow over PartitionKey",
        "start_utc_offset": start,
        "end_utc_offset": stamp(),
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "resource_limits": "one container; 2 CPUs; 4 GB; youki OCI runtime",
        "hardware_basis": "AMD Ryzen 3 7320U, 8 logical cores, 5.7 GB RAM; WSL Ubuntu-22.04, 2.7 GiB RAM, 1.0 GiB swap",
        "container": {
            "image": IMAGE,
            "runtime": RUNTIME,
            "seastar_memory": SEASTAR_MEMORY,
            "seastar_smp": 2,
            "host_port_map": PORT,
        },
        "subset": info.as_ref().map(|d| json!({
            "wide_csv": d.wide_csv.to_string_lossy(),
            "rows": d.rows,
            "point_partition": d.partition,
            "range_low": d.low,
            "range_high": d.high,
            "point_rows": d.point_rows,
            "range_rows": d.range_rows,
            "shelfb_point_rows": d.point_data.len(),
            "shelfb_range_rows": d.range_data.len(),
        })),
        "point": point,
        "range": range,
        "shelfb_point": shelf_point,
        "shelfb_range": shelf_range,
    });
    let path = args.out.join(format!(
        "FULL_SCYLLA_WIDECOLUMN_PAIR_{}.json",
        Local::now().format("%Y-%m-%d_%H-%M-%S")
    ));
    if let Err(error) = fs::write(&path, serde_json::to_string_pretty(&document).unwrap()) {
        eprintln!("cannot write evidence: {error}");
        std::process::exit(2);
    }
    println!("result={}", path.display());
}
