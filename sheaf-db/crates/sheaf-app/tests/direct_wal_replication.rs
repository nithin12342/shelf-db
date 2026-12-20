// Timestamp: 2026-12-20_21-40-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// direct_wal_replication.rs - DC-08 SR-03.
// Replicates a real write batch over the local TCP adapter, replays both
// shard WALs, and compares the recovered query output with the baseline.

use sheaf_app::engine_bridge;
use sheaf_app::topological;
use sheaf_engine::sharding::recovery::{replicate_and_recover, RecoveryConfig};
use sheaf_runtime::replication::SectionDelta;

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n";

fn write_statements() -> Vec<String> {
    let rows = [(0u64, 0u64, 2u64), (60, 1, 3), (120, 2, 5)];
    rows.iter()
        .enumerate()
        .map(|(index, (time, bucket, size))| {
            format!(
                "INSERT HYPERCELL Tick({}) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: {time}, bucket: {bucket}, price: 10.0, size: {size} }} CONTINUOUS [1.0, 0.0];",
                1000 + index
            )
        })
        .collect()
}

#[test]
fn dc08_wal_replication_recovery_matches_baseline_output() {
    engine_bridge::initialize();
    let statements = write_statements();
    let writes: Vec<SectionDelta> = statements
        .iter()
        .enumerate()
        .map(|(index, statement)| {
            SectionDelta::new(index as u64 + 1, 1000 + index as u64, statement.as_bytes().to_vec())
        })
        .collect();
    let query = "MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, SUM(t.size) };";
    let program = String::from(DDL);
    let mut baseline_source = program.clone();
    for statement in &statements {
        baseline_source.push_str(statement);
        baseline_source.push('\n');
    }
    baseline_source.push_str(query);
    let baseline = topological::execute(&baseline_source).expect("baseline query");

    let dir = std::env::temp_dir();
    let sender_wal = dir.join(format!("sheaf_dc08_sender_{}.wal", std::process::id()));
    let receiver_wal = dir.join(format!("sheaf_dc08_receiver_{}.wal", std::process::id()));
    let _ = std::fs::remove_file(&sender_wal);
    let _ = std::fs::remove_file(&receiver_wal);
    let config = RecoveryConfig {
        shard_id: 9,
        sender_wal: sender_wal.clone(),
        receiver_wal: receiver_wal.clone(),
        program,
        query: query.to_owned(),
    };
    let recovered = replicate_and_recover(&config, &writes).expect("replicated recovery");
    assert!(sender_wal.exists(), "sender WAL must exist after recovery");
    assert!(receiver_wal.exists(), "receiver WAL must exist after recovery");
    let _ = std::fs::remove_file(&sender_wal);
    let _ = std::fs::remove_file(&receiver_wal);

    let expected = engine_bridge::output_to_engine(baseline);
    assert_eq!(recovered.columns, expected.columns);
    assert_eq!(recovered.rows, expected.rows);
    assert_eq!(recovered.rows.len(), 3);
}
