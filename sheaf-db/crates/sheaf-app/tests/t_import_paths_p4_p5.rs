// Timestamp: 2026-12-21_09-35-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_import_paths_p4_p5.rs - Phase 2 import gates P4 (sharded import) and P5
// (WAL replication import) on Datasets C and E.

use sheaf_app::engine_bridge;
use sheaf_app::topological;
use sheaf_engine::query::model::QueryDataset;
use sheaf_engine::sharding::fanout::execute_sharded;
use sheaf_engine::sharding::manifest::persist_and_reload;
use sheaf_engine::sharding::recovery::{replicate_and_recover_report, RecoveryConfig};
use sheaf_runtime::replication::SectionDelta;
use sheaf_storage::bcsf::builder::BcsfBuilder;
use sheaf_storage::bcsf::segment::write_segment;
use sheaf_vcs::sharding::cover::{build, edge_id, Cell};
use std::path::{Path, PathBuf};

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n";

fn verification_data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/verification_2026-12-21_08-48-39/data")
        .join(name)
}

fn read_rows(path: &Path) -> Vec<Vec<String>> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        .collect()
}

fn expected_value(path: &[&str]) -> f64 {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../results/verification_2026-12-21_08-48-39/expected/cases.json"),
    )
    .expect("read expected cases");
    let json: serde_json::Value = serde_json::from_str(&text).expect("expected JSON");
    let mut node = &json;
    for key in path {
        node = &node[*key];
    }
    node.as_f64().expect("numeric expected value")
}

fn dataset_c_segment() -> PathBuf {
    let mut builder = BcsfBuilder::new();
    let discrete = [0u8; 16];
    builder.push_slice(0, &[], &discrete, &[1.0, 0.0], &[]);
    for _ in 0..999 {
        builder.push_slice(1, &[0], &discrete, &[1.0, 0.0], &[]);
    }
    let reader = builder.finish();
    let path = std::env::temp_dir().join(format!("sheaf_p4_dataset_c_{}.bcsf", std::process::id()));
    let _ = std::fs::remove_file(&path);
    write_segment(&reader, &path, 1, 2).expect("write Dataset C segment");
    path
}

fn dataset_c_program() -> String {
    let mut program = String::from(DDL);
    for id in 1..=1000u64 {
        program.push_str(&format!(
            "INSERT CELL Symbol({id}) DISCRETE {{ sym_id: {id} }} CONTINUOUS [1.0, 0.0];\n"
        ));
    }
    for id in 1..1000u64 {
        let tick_id = edge_id(id, id + 1);
        program.push_str(&format!(
            "INSERT HYPERCELL Tick({tick_id}) OVER BOUNDARY [Symbol({id})] DISCRETE {{ time: {}, bucket: {id}, price: 10.0, size: {id} }} CONTINUOUS [1.0, 0.0];\n",
            id - 1
        ));
    }
    program
}

#[test]
fn p4_sharded_dataset_c_matches_unsharded_output() {
    engine_bridge::initialize();
    let mut cells = Vec::new();
    let mut edges = Vec::new();
    for id in 1..=1000u64 {
        cells.push(Cell { id, dim: 0, value: id as f32 });
    }
    for id in 1..1000u64 {
        cells.push(Cell { id: edge_id(id, id + 1), dim: 1, value: id as f32 * 0.5 });
        edges.push((id, id + 1));
    }
    let cover = build(&cells, &edges, 4).expect("4-shard cover");
    let manifest_path = std::env::temp_dir().join(format!(
        "sheaf_p4_manifest_{}.shard",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&manifest_path);
    let _ = std::fs::remove_file(manifest_path.with_extension("ghosts"));
    let manifest = persist_and_reload(&cover, &manifest_path).expect("persist manifest");
    let segment_path = dataset_c_segment();
    let dataset = QueryDataset::new(dataset_c_program(), segment_path.clone(), 1);
    let query = "MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.time, t.size };";
    let result = execute_sharded(&manifest, query, &dataset);

    let mut removed = vec![manifest_path.clone(), manifest_path.with_extension("ghosts"), segment_path.clone()];
    for path in removed.drain(..) {
        let _ = std::fs::remove_file(path);
    }
    let result = result.expect("P4 sharded Dataset C query must run");
    assert!(result.conflicts.is_empty());
    assert_eq!(result.shards_executed, 4);
    let reference = topological::execute_bulk(&dataset.full_source(query))
        .expect("unsharded reference query");
    let expected = engine_bridge::output_to_engine(reference);
    assert_eq!(result.output.columns, expected.columns);
    assert_eq!(result.output.rows, expected.rows);
    assert_eq!(result.output.rows.len(), 999);
}

#[test]
fn p5_wal_replication_on_dataset_e_matches_baseline_and_expected_sum() {
    engine_bridge::initialize();
    let rows = read_rows(&verification_data("edge_trade.csv"));
    assert_eq!(rows.len(), 12);
    let mut program = String::from(
        "DEFINE CELL TYPE EdgeRow (dim: 0, discrete: { e_id: u64, e_name: string, e_segment: string, e_balance: f64 }, continuous: Float32[1]);\n\
DEFINE HYPERCELL TYPE Edge (dim: 1, discrete: { }, continuous: Float32[1]);\n\
DEFINE MORPHISM EdgeRowToEdge: EdgeRow -> Edge USING PROJECTION { } AND MATRIX [[1.0]];\n",
    );
    let mut writes = Vec::new();
    let mut baseline_source = program.clone();
    for row in &rows {
        let id: u64 = row[0].parse().unwrap();
        let cell_stmt = format!(
            "INSERT CELL EdgeRow({}) DISCRETE {{ e_id: {id}, e_name: \"{}\", e_segment: \"{}\", e_balance: {} }} CONTINUOUS [{}];",
            1_000_000 + id,
            row[1].replace('"', "\\\""),
            row[2].replace('"', "\\\""),
            row[3],
            row[3]
        );
        let hyper_stmt = format!(
            "INSERT HYPERCELL Edge({}) OVER BOUNDARY [EdgeRow({})] DISCRETE {{ }} CONTINUOUS [{}];",
            1_500_000 + id,
            1_000_000 + id,
            row[3]
        );
        let payload = format!("{cell_stmt}\n{hyper_stmt}");
        writes.push(SectionDelta::new(id, 1_000_000 + id, payload.as_bytes().to_vec()));
        baseline_source.push_str(&payload);
        baseline_source.push('\n');
    }
    let query = "MATCH HYPERCELL e: Edge OVER (r: EdgeRow) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { COUNT(r.e_id), SUM(r.e_balance) };";
    baseline_source.push_str(query);
    let baseline = topological::execute(&baseline_source).expect("baseline Dataset E query");
    let baseline_engine = engine_bridge::output_to_engine(baseline);
    program.push_str("");
    let dir = std::env::temp_dir();
    let sender_wal = dir.join(format!("sheaf_p5_sender_{}.wal", std::process::id()));
    let receiver_wal = dir.join(format!("sheaf_p5_receiver_{}.wal", std::process::id()));
    let _ = std::fs::remove_file(&sender_wal);
    let _ = std::fs::remove_file(&receiver_wal);
    let config = RecoveryConfig {
        shard_id: 17,
        sender_wal: sender_wal.clone(),
        receiver_wal: receiver_wal.clone(),
        program,
        query: query.to_owned(),
    };
    let (report, recovered) =
        replicate_and_recover_report(&config, &writes).expect("P5 replicated recovery");
    assert!(sender_wal.exists(), "sender WAL must exist");
    assert!(receiver_wal.exists(), "receiver WAL must exist");
    assert!(report.matched_baseline);
    assert_eq!(report.transferred, 12);
    assert_eq!(report.sender_applied, 12);
    assert_eq!(report.receiver_applied, 12);
    assert_eq!(report.sender_last_sequence, 12);
    assert_eq!(report.receiver_last_sequence, 12);
    if let Some(reason) = &report.sender_backend_fallback {
        assert!(!reason.is_empty(), "a fallback must have a named cause");
    }
    if let Some(reason) = &report.receiver_backend_fallback {
        assert!(!reason.is_empty(), "a fallback must have a named cause");
    }
    println!(
        "P5 report fallback sender={:?} receiver={:?}",
        report.sender_backend_fallback, report.receiver_backend_fallback
    );
    assert_eq!(recovered.columns, baseline_engine.columns);
    assert_eq!(recovered.rows, baseline_engine.rows);
    assert_eq!(baseline_engine.rows[0][0], recovered.rows[0][0]);
    let count = match &recovered.rows[0][0] {
        sheaf_engine::query::model::EngineValue::Int(v) => *v,
        other => panic!("expected integer count, got {other:?}"),
    };
    assert_eq!(count, 12);
    let sum = match &recovered.rows[0][1] {
        sheaf_engine::query::model::EngineValue::Float(v) => *v,
        sheaf_engine::query::model::EngineValue::Int(v) => *v as f64,
        other => panic!("expected numeric sum, got {other:?}"),
    };
    assert!((sum - expected_value(&["expected", "dataset_e", "edge_balance_sum"])).abs() < 1e-6);
    let _ = std::fs::remove_file(&sender_wal);
    let _ = std::fs::remove_file(&receiver_wal);
}
