// Timestamp: 2026-12-20_21-40-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// direct_shard_fanout.rs - DC-07 SR-02.
// Executes a real TQL query over a persisted 4-shard manifest and compares
// the merged output with the unsharded production output.

use sheaf_app::engine_bridge;
use sheaf_app::topological;
use sheaf_engine::query::model::QueryDataset;
use sheaf_engine::sharding::fanout::execute_sharded;
use sheaf_engine::sharding::manifest::persist_and_reload;
use sheaf_storage::bcsf::builder::BcsfBuilder;
use sheaf_storage::bcsf::segment::write_segment;
use sheaf_vcs::sharding::cover::{build, edge_id, Cell};

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n";

fn cover_and_program() -> (sheaf_vcs::sharding::Cover, String) {
    let mut cells = Vec::new();
    let mut edges = Vec::new();
    for id in 1..=8u64 {
        cells.push(Cell { id, dim: 0, value: id as f32 });
    }
    for id in 1..8u64 {
        cells.push(Cell { id: edge_id(id, id + 1), dim: 1, value: id as f32 * 0.5 });
        edges.push((id, id + 1));
    }
    let cover = build(&cells, &edges, 4).expect("4-shard cover");

    let mut program = String::from(DDL);
    for id in 1..=8u64 {
        program.push_str(&format!(
            "INSERT CELL Symbol({id}) DISCRETE {{ sym_id: {id} }} CONTINUOUS [1.0, 0.0];\n"
        ));
    }
    for id in 1..8u64 {
        let tick_id = edge_id(id, id + 1);
        let time = id - 1;
        program.push_str(&format!(
            "INSERT HYPERCELL Tick({tick_id}) OVER BOUNDARY [Symbol({id})] DISCRETE {{ time: {time}, bucket: {id}, price: 10.0, size: {id} }} CONTINUOUS [1.0, 0.0];\n"
        ));
    }
    (cover, program)
}

fn real_segment() -> std::path::PathBuf {
    let mut builder = BcsfBuilder::new();
    let discrete = [0u8; 16];
    builder.push_slice(0, &[], &discrete, &[1.0, 0.0], &[]);
    for _ in 0..7 {
        builder.push_slice(1, &[0], &discrete, &[1.0, 0.0], &[]);
    }
    let reader = builder.finish();
    let path = std::env::temp_dir().join(format!(
        "sheaf_dc07_segment_{}.bcsf",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    write_segment(&reader, &path, 1, 2).expect("write real BCSF segment");
    path
}

#[test]
fn dc07_sharded_fanout_matches_unsharded_output() {
    engine_bridge::initialize();
    let (cover, program) = cover_and_program();
    let manifest_path = std::env::temp_dir().join(format!(
        "sheaf_dc07_manifest_{}.shard",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&manifest_path);
    let _ = std::fs::remove_file(manifest_path.with_extension("ghosts"));
    let manifest = persist_and_reload(&cover, &manifest_path).expect("persisted manifest");
    let segment_path = real_segment();
    let dataset = QueryDataset::new(program, segment_path.clone(), 1);
    let query = "MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.time, t.size };";
    let result = execute_sharded(&manifest, query, &dataset).expect("sharded fan-out");
    let reference = topological::execute(&dataset.full_source(query)).expect("reference query");
    let expected = engine_bridge::output_to_engine(reference);

    let _ = std::fs::remove_file(&manifest_path);
    let _ = std::fs::remove_file(manifest_path.with_extension("ghosts"));
    let _ = std::fs::remove_file(&segment_path);

    assert!(result.conflicts.is_empty());
    assert_eq!(result.shards_executed, 4);
    assert_eq!(result.output.columns, expected.columns);
    assert_eq!(result.output.rows, expected.rows);
    assert_eq!(result.output.rows.len(), 7);
}
