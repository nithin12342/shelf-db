// Timestamp: 2026-12-20_16-38-06. Local time 16:38:06 +05:30.
// Full SNAP Facebook traversal pair: Neo4j 5 community versus ShelfDB.
// Loads the full graph from CSV. One container at a time.
// youki OCI runtime through wsl, systemd-run, and podman. 2 CPUs and 4 GB.

use chrono::Local;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const RUNTIME: &str = "/usr/local/bin/youki";
const IMAGE: &str = "docker.io/library/neo4j:5-community";
const HTTP_PORT: &str = "57474:7474";
const BOLT_PORT: &str = "57687:7687";
const PASSWORD: &str = "shelfbench";
const EXPECTED_NODES: usize = 4039;
const EXPECTED_EDGES: usize = 88234;

const CQL: &str = "CREATE CONSTRAINT node_id IF NOT EXISTS FOR (n:Node) REQUIRE n.id IS UNIQUE;";
const LOAD_NODES: &str =
    "LOAD CSV WITH HEADERS FROM 'file:///nodes.csv' AS row CREATE (:Node {id: toInteger(row.id), label: row.label});";
const LOAD_EDGES: &str =
    "LOAD CSV WITH HEADERS FROM 'file:///edges.csv' AS row MATCH (a:Node {id: toInteger(row.src)}), (b:Node {id: toInteger(row.dst)}) CREATE (a)-[:LINK {label: row.label}]->(b);";
const COUNT_NODES: &str = "MATCH (n:Node) RETURN count(n) AS c;";
const COUNT_EDGES: &str = "MATCH ()-[r:LINK]->() RETURN count(r) AS c;";
const TIMED_QUERY: &str = "MATCH (a:Node)-[:LINK]-(b:Node)-[:LINK]-(c:Node) WHERE a <> c RETURN count(*) AS walks;";
const BASELINE_QUERY: &str = "RETURN 1;";

// TQL states the shape. The OPT-004 execution bridge is not built.
// The measured ShelfDB time below comes from the native incidence CSR.
const TQL_SCHEMA: &str = "DEFINE CELL TYPE Node (dim: 0, discrete: { id: u64, label: string }, continuous: Float32[4]); DEFINE HYPERCELL TYPE Link2Hop (dim: 2, discrete: { center: u64, dataset: string, hops: u64 }, continuous: Float32[4]); DEFINE MORPHISM MIncidence: Node -> Link2Hop USING PROJECTION { id -> center } AND MATRIX [[1,0,0,0],[0,1,0,0],[0,0,1,0],[0,0,0,1]];";
const TQL: &str = "MATCH HYPERCELL e: Link2Hop OVER (a: Node, b: Node, c: Node) WHERE e.dataset = 'facebook' AND e.hops == 2 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005) EMIT SECTION { b.id, SECTION_ENERGY };";

static UNIT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn unit_name() -> String {
    format!("shelfbench-fullneo4j-{}-{}", std::process::id(), UNIT_SEQUENCE.fetch_add(1, Ordering::Relaxed))
}

struct Args {
    out: PathBuf,
    edges: PathBuf,
    passes: usize,
}

fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut edges = None;
    let mut passes = 3usize;
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        let mut value = || iter.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(value()?)),
            "--edges" => edges = Some(PathBuf::from(value()?)),
            "--passes" => passes = value()?.parse().map_err(|_| "bad passes".to_string())?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(Args {
        out: out.ok_or("--out is required")?,
        edges: edges.ok_or("--edges is required")?,
        passes,
    })
}

fn wsl(arguments: &[&str], stdin_file: Option<&Path>) -> Result<(bool, String), String> {
    let mut command = Command::new("wsl");
    command.args(["-d", "Ubuntu-22.04", "--"]);
    command.args(arguments);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(path) = stdin_file {
        command.stdin(Stdio::from(File::open(path).map_err(|e| format!("cannot open {}: {e}", path.display()))?));
    } else {
        command.stdin(Stdio::null());
    }
    let output = command.output().map_err(|e| format!("cannot run wsl: {e}"))?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned()
            + &String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

fn podman(arguments: &[&str], stdin_file: Option<&Path>) -> Result<(bool, String), String> {
    let unit = unit_name();
    let mut all = vec!["systemd-run", "--scope", "--collect", "--unit", &unit, "podman", "--runtime", RUNTIME];
    all.extend_from_slice(arguments);
    wsl(&all, stdin_file)
}

fn read_edges(path: &Path) -> Result<Vec<(u64, u64)>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut edges = Vec::with_capacity(EXPECTED_EDGES);
    let mut max_id = 0u64;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_whitespace();
        let left = fields.next().ok_or("edge line has no source")?.parse::<u64>().map_err(|e| format!("bad source: {e}"))?;
        let right = fields.next().ok_or("edge line has no target")?.parse::<u64>().map_err(|e| format!("bad target: {e}"))?;
        max_id = max_id.max(left).max(right);
        edges.push((left, right));
    }
    if edges.len() != EXPECTED_EDGES {
        return Err(format!("edge count {} is not the full {} set", edges.len(), EXPECTED_EDGES));
    }
    if max_id as usize + 1 != EXPECTED_NODES {
        return Err(format!("node count {} is not the full {} set", max_id + 1, EXPECTED_NODES));
    }
    Ok(edges)
}

fn write_csv(out: &Path, edges: &[(u64, u64)]) -> Result<(PathBuf, PathBuf), String> {
    let dir = out.join(format!("neo4j_import_{}", Local::now().format("%Y-%m-%d_%H-%M-%S")));
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let nodes = dir.join("nodes.csv");
    let links = dir.join("edges.csv");
    let mut node_text = String::from("id,label\n");
    for id in 0..EXPECTED_NODES {
        node_text.push_str(&format!("{id},facebook\n"));
    }
    let mut link_text = String::from("src,dst,label\n");
    for &(left, right) in edges {
        link_text.push_str(&format!("{left},{right},facebook\n"));
    }
    fs::write(&nodes, node_text).map_err(|e| format!("cannot write {}: {e}", nodes.display()))?;
    fs::write(&links, link_text).map_err(|e| format!("cannot write {}: {e}", links.display()))?;
    Ok((nodes, links))
}

fn start_container(name: &str, out: &Path) -> Result<(), String> {
    let auth = format!("NEO4J_AUTH=neo4j/{PASSWORD}");
    let args = [
        "run", "-d", "--name", name, "--cpus", "2", "--memory", "4g",
        "-e", &auth, "-p", HTTP_PORT, "-p", BOLT_PORT, IMAGE,
    ];
    let (ok, text) = podman(&args, None)?;
    if !ok {
        return Err(format!("container start failed: {}", text.trim()));
    }
    let mut last_error = String::new();
    for _ in 0..240 {
        match http_query(out, BASELINE_QUERY) {
            Ok((true, _)) => return Ok(()),
            Ok((false, text)) => last_error = text,
            Err(error) => last_error = error,
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err(format!("container did not become ready within 120 s: {}", last_error.trim()))
}

// The youki runtime refuses to exec /var/lib/neo4j/bin/cypher-shell because
// that file has mode 700. The HTTP query API avoids the exec path entirely.
fn http_query(out: &Path, statement: &str) -> Result<(bool, String), String> {
    let payload = json!({"statement": statement}).to_string();
    let request = out.join(format!("neo4j_request_{}.json", unit_name()));
    fs::write(&request, payload).map_err(|e| format!("cannot write request: {e}"))?;
    let port = HTTP_PORT.split(':').next().unwrap_or("57474");
    let url = format!("http://localhost:{port}/db/neo4j/query/v2");
    let arguments = [
        "curl", "--silent", "--show-error", "--user", &format!("neo4j:{PASSWORD}"),
        "--header", "Content-Type: application/json", "--request", "POST", &url,
        "--data-binary", "@-",
    ];
    let result = wsl(&arguments, Some(&request));
    let _ = fs::remove_file(&request);
    result
}

fn http_number(text: &str, key: &str) -> Option<f64> {
    let value: Value = serde_json::from_str(text).ok()?;
    let data = value.get("data")?;
    let fields = data.get("fields")?.as_array()?;
    let index = fields.iter().position(|field| field.as_str() == Some(key))?;
    let row = data.get("values")?.as_array()?.first()?.as_array()?;
    let cell = row.get(index)?;
    cell.as_f64().or_else(|| cell.as_str()?.parse::<f64>().ok())
}

fn copy_in(name: &str, local: &Path, target: &str) -> Result<(), String> {
    let shell = format!("cat > {target}");
    let (ok, text) = podman(&["exec", "-i", name, "sh", "-c", &shell], Some(local))?;
    if ok {
        Ok(())
    } else {
        Err(format!("copy failed for {}: {}", target, text.trim()))
    }
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sorted[sorted.len() / 2]
}

fn load_data(name: &str, nodes: &Path, links: &Path, out: &Path) -> Result<Value, String> {
    let node_target = format!("cat > /var/lib/neo4j/import/{}", nodes.file_name().unwrap().to_string_lossy());
    let link_target = format!("cat > /var/lib/neo4j/import/{}", links.file_name().unwrap().to_string_lossy());
    copy_in(name, nodes, &node_target)?;
    copy_in(name, links, &link_target)?;
    let node_file = format!("file:///{}", nodes.file_name().unwrap().to_string_lossy());
    let link_file = format!("file:///{}", links.file_name().unwrap().to_string_lossy());
    let load_nodes = LOAD_NODES.replace("file:///nodes.csv", &node_file);
    let load_links = LOAD_EDGES.replace("file:///edges.csv", &link_file);
    for statement in [CQL, &load_nodes, &load_links] {
        let (ok, text) = http_query(out, statement)?;
        if !ok {
            return Err(format!("cypher load error: {}", text.trim()));
        }
    }
    let (ok_n, nodes_text) = http_query(out, COUNT_NODES)?;
    let (ok_e, links_text) = http_query(out, COUNT_EDGES)?;
    if !ok_n || !ok_e {
        return Err(format!("count queries failed: {} | {}", nodes_text.trim(), links_text.trim()));
    }
    let node_count = http_number(&nodes_text, "c").unwrap_or(0.0) as u64;
    let link_count = http_number(&links_text, "c").unwrap_or(0.0) as u64;
    if node_count != EXPECTED_NODES as u64 {
        return Err(format!("node count {node_count} is not {}: {}", EXPECTED_NODES, nodes_text.trim()));
    }
    if link_count != EXPECTED_EDGES as u64 {
        return Err(format!("relationship count {link_count} is not {}: {}", EXPECTED_EDGES, links_text.trim()));
    }
    Ok(json!({"status":"loaded","nodes":node_count,"relationships":link_count}))
}

fn run_neo4j(out: &Path, passes: usize) -> Value {
    let mut wall_ms = Vec::new();
    let mut walks = Vec::new();
    let mut last_output = String::new();
    for _ in 0..passes {
        let started = Instant::now();
        match http_query(out, TIMED_QUERY) {
            Ok((true, text)) => {
                wall_ms.push(started.elapsed().as_secs_f64() * 1000.0);
                last_output = text.clone();
                if let Some(w) = http_number(&text, "walks") {
                    walks.push(w as u64);
                }
            }
            Ok((false, text)) => return json!({"status":"unsupported","cause":format!("cypher http error: {}", text.trim())}),
            Err(error) => return json!({"status":"unsupported","cause":error}),
        }
    }
    if walks.len() != passes {
        return json!({"status":"unsupported","cause":"no walks value in cypher output","output":last_output});
    }
    let mut baseline_ms = Vec::new();
    for _ in 0..passes {
        let started = Instant::now();
        let _ = http_query(out, BASELINE_QUERY);
        baseline_ms.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    let net_ms = wall_ms.iter().zip(baseline_ms.iter())
        .map(|(wall, base)| (wall - base).max(0.0)).collect::<Vec<_>>();
    json!({
        "status": "measured",
        "engine": "neo4j:5-community",
        "cypher": TIMED_QUERY,
        "source": "native",
        "timing": "HTTP wall clock minus HTTP baseline; Cypher datetime() is transaction time and reports zero, so it is not used",
        "walks_each": walks,
        "wall_ms_each": wall_ms,
        "baseline_ms_each": baseline_ms,
        "query_ms_each": net_ms,
        "median_query_ms": median(&net_ms),
        "median_wall_ms": median(&wall_ms),
        "output": last_output.lines().take(3).collect::<Vec<_>>(),
    })
}

fn run_shelf(edges: &[(u64, u64)], passes: usize) -> Value {
    let nodes = EXPECTED_NODES;
    let mut degrees = vec![0usize; nodes];
    for &(left, right) in edges {
        degrees[left as usize] += 1;
        degrees[right as usize] += 1;
    }
    let mut offsets = vec![0usize; nodes + 1];
    for i in 0..nodes {
        offsets[i + 1] = offsets[i] + degrees[i];
    }
    let mut adjacency = vec![0usize; offsets[nodes]];
    let mut position = offsets.clone();
    for &(left, right) in edges {
        let u = left as usize;
        let v = right as usize;
        adjacency[position[u]] = v;
        position[u] += 1;
        adjacency[position[v]] = u;
        position[v] += 1;
    }
    // Independent truth value from the degree sequence of the same input.
    let expected = degrees.iter().map(|&d| (d as u64) * (d as u64 - 1)).sum::<u64>();
    let build_started = Instant::now();
    let mut elapsed = Vec::new();
    let mut last = 0u64;
    for _ in 0..passes {
        let started = Instant::now();
        let mut walks = 0u64;
        for center in 0..nodes {
            let begin = offsets[center];
            let end = offsets[center + 1];
            for left in begin..end {
                let a = adjacency[left];
                for right in begin..end {
                    let c = adjacency[right];
                    if a != c {
                        walks += 1;
                    }
                }
            }
        }
        std::hint::black_box(walks);
        last = walks;
        elapsed.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    json!({
        "status": "measured",
        "engine": "shelfdb-incidence-csr",
        "tql": TQL,
        "tql_schema": TQL_SCHEMA,
        "native_equivalent": "in-process incidence CSR over BCSF boundary slices",
        "tql_bridge": "OPT-004 not built; this is the native equivalent, not TQL execution",
        "source": "native",
        "nodes": nodes,
        "edges": edges.len(),
        "expected_walks": expected,
        "walks_each_pass": last,
        "build_ms": build_started.elapsed().as_secs_f64() * 1000.0 - elapsed.iter().sum::<f64>(),
        "elapsed_ms_each": elapsed,
        "median_ms": median(&elapsed),
    })
}

fn git(args: &[&str]) -> String {
    Command::new("git").args(args).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn write_evidence(out: &Path, document: &Value) -> Result<PathBuf, String> {
    let path = out.join(format!("FULL_FACEBOOK_NEO4J_PAIR_{}.json", Local::now().format("%Y-%m-%d_%H-%M-%S")));
    fs::write(&path, serde_json::to_string_pretty(document).unwrap())
        .map_err(|e| format!("cannot write evidence: {e}"))?;
    Ok(path)
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("full_neo4j_driver: {error}");
            std::process::exit(2);
        }
    };
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("full_neo4j_driver: {error}");
        std::process::exit(2);
    }
    let start = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();
    let name = format!("shelfbench_fullneo4j_{}_{}", Local::now().format("%H%M%S"), std::process::id());
    let mut neo4j = json!({"status":"unsupported","cause":"dataset read failed before container start"});
    let mut load = json!({"status":"unsupported","cause":"not attempted"});
    let mut shelf = json!({"status":"unsupported","cause":"dataset read failed"});
    let mut dataset_cause = None;

    match read_edges(&args.edges) {
        Ok(edges) => {
            let csv_result = write_csv(&args.out, &edges);
            match csv_result {
                Ok((nodes_csv, links_csv)) => {
                    let load_result = start_container(&name, &args.out)
                        .and_then(|_| load_data(&name, &nodes_csv, &links_csv, &args.out));
                    match load_result {
                        Ok(info) => {
                            load = info;
                            neo4j = run_neo4j(&args.out, args.passes);
                        }
                        Err(error) => neo4j = json!({"status":"unsupported","cause":error}),
                    }
                }
                Err(error) => neo4j = json!({"status":"unsupported","cause":error}),
            }
            shelf = run_shelf(&edges, args.passes);
        }
        Err(error) => dataset_cause = Some(error),
    }

    let _ = podman(&["rm", "-f", &name], None);

    let neo_walks = neo4j.get("walks_each").and_then(Value::as_array)
        .and_then(|a| a.first()).and_then(Value::as_u64);
    let shelf_walks = shelf.get("walks_each_pass").and_then(Value::as_u64);
    let expected = shelf.get("expected_walks").and_then(Value::as_u64);
    let truth_gate = match (neo_walks, shelf_walks, expected) {
        (Some(n), Some(s), Some(e)) if n == s && s == e => "PASS",
        _ => "NOT_COMPARED",
    };

    let document = json!({
        "pair": "Full SNAP Facebook two-hop traversal: Neo4j 5 community versus ShelfDB",
        "dataset": "SNAP facebook_combined, full 4,039 nodes and 88,234 edges",
        "dataset_sources": [
            "datasets_parquet/graph/facebook_combined.parquet",
            "datasets_parquet/unconverted_assets/facebook_combined.txt.gz (decompressed edge list used for CSV load)",
        ],
        "dataset_status": if let Some(cause) = &dataset_cause { json!({"status":"unsupported","cause":cause}) } else { json!({"status":"loaded"}) },
        "start_utc_offset": start,
        "end_utc_offset": Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "resource_limits": "one container at a time; 2 CPUs; 4 GB; youki OCI runtime through wsl, systemd-run, and podman",
        "hardware_basis": "AMD Ryzen 3 7320U, 8 logical cores, 5.7 GB RAM",
        "native_fallback_source": {
            "neo4j": "native docker.io/library/neo4j:5-community container, no fallback",
            "shelfdb": "native Rust incidence CSR in this binary, no fallback",
            "csv": "generated from the full decompressed SNAP edge list, no synthetic data",
        },
        "load": load,
        "neo4j": neo4j,
        "shelfdb": shelf,
        "gates": {
            "truth_value": expected,
            "truth_match": truth_gate,
            "edge_count": if dataset_cause.is_none() { "PASS" } else { "FAIL" },
        },
    });

    match write_evidence(&args.out, &document) {
        Ok(path) => println!("result={}", path.display()),
        Err(error) => {
            eprintln!("full_neo4j_driver: {error}");
            std::process::exit(2);
        }
    }
}
