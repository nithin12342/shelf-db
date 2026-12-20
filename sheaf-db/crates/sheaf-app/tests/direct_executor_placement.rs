// Timestamp: 2026-12-20_21-40-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// direct_executor_placement.rs - DC-04 HT-04.
// Executes a real TQL query over a real multi-partition BCSF dataset through
// execute_placed_query and compares it with the unpartitioned executor.

use sheaf_app::engine_bridge;
use sheaf_app::topological;
use sheaf_engine::query::model::QueryDataset;
use sheaf_engine::tiering::scheduler_bridge::execute_placed_report;
use sheaf_storage::bcsf::builder::BcsfBuilder;
use sheaf_storage::bcsf::segment::{open_segment, write_segment};

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n";

fn dataset_program() -> String {
    let mut source = String::from(DDL);
    for (index, (time, bucket, size)) in [(0u64, 0u64, 2u64), (60, 1, 3)].iter().enumerate() {
        source.push_str(&format!(
            "INSERT HYPERCELL Tick({}) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: {time}, bucket: {bucket}, price: 10.0, size: {size} }} CONTINUOUS [1.0, 0.0];\n",
            1000 + index
        ));
    }
    source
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
        "sheaf_dc04_segment_{}.bcsf",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    write_segment(&reader, &path, 1, 2).expect("write real BCSF segment");
    path
}

#[test]
fn dc04_placed_query_matches_unpartitioned_output() {
    engine_bridge::initialize();
    let path = real_segment();
    let reader = open_segment(&path).expect("open segment");
    assert_eq!(reader.len(), 8);
    let dataset = QueryDataset::new(dataset_program(), path.clone(), 1);
    let query = "MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, SUM(t.size) };";
    let (report, placed) = execute_placed_report(query, &dataset).expect("placed query");
    let reference = topological::execute(&dataset.full_source(query)).expect("reference query");
    let _ = std::fs::remove_file(&path);

    assert!(report.partitions >= 2, "expected multiple partitions, got {}", report.partitions);
    assert_eq!(placed.columns, reference.columns);
    assert_eq!(placed.rows, engine_bridge::output_to_engine(reference).rows);
    assert_eq!(placed.tql, Some(dataset.full_source(query)));
}
