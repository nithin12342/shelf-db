// Timestamp: 2026-12-21_09-10-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_work_packages_verification.rs - WP1 and WP2 production wiring on real data.
//
// WP1 runs the Morton tiling, fused multiply-add scan, and parallel scan over
// segments built from Dataset A and Dataset D stalks. The expected sums come
// from the same CSV values through an independent sequential walk.
// WP2 runs a placed query through the production partition router, sidecar
// load gate, and segment set lookup, and checks the named error paths.

use sheaf_app::engine_bridge;
use sheaf_app::topological;
use sheaf_engine::query::fiber_bridge;
use sheaf_engine::query::model::QueryDataset;
use sheaf_engine::query::partition_sidecar::{load_verified_sidecar, persist_sidecar};
use sheaf_engine::query::segment_lookup::locate_cell;
use sheaf_engine::tiering::scheduler_bridge::execute_placed_report;
use sheaf_storage::bcsf::builder::BcsfBuilder;
use sheaf_storage::bcsf::partition::partition_reader;
use sheaf_storage::bcsf::segment::{open_segment, write_segment, SegmentRef, SegmentSet};
use std::path::{Path, PathBuf};

fn verification_data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/verification_2026-12-21_08-48-39/data")
        .join(name)
}

fn clean_data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean")
        .join(name)
}

fn read_rows(path: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        .collect()
}

fn segment_from_values(path: &Path, values: &[f32], generation: u64, fingerprint: u64) {
    let mut builder = BcsfBuilder::new();
    let discrete = [0u8; 16];
    for value in values {
        builder.push_slice(0, &[], &discrete, &[*value], &[]);
    }
    let reader = builder.finish();
    let _ = std::fs::remove_file(path);
    write_segment(&reader, path, generation, fingerprint).expect("write real BCSF segment");
}

fn naive_sum(values: &[f32]) -> f64 {
    values.iter().map(|value| *value as f64).sum()
}

#[test]
fn wp1_scan_kernels_match_naive_on_dataset_a() {
    let mut values: Vec<f32> = Vec::new();
    for row in read_rows(&clean_data("customer.csv")) {
        values.push(row[3].parse::<f64>().expect("customer balance") as f32);
    }
    for row in read_rows(&clean_data("orders.csv")) {
        values.push(row[3].parse::<f64>().expect("order total") as f32);
    }
    for row in read_rows(&clean_data("lineitem.csv")) {
        values.push(row[4].parse::<f64>().expect("line item price") as f32);
    }
    let expected_cells = 100 + 400 + 800;
    assert_eq!(values.len(), expected_cells);

    let path = std::env::temp_dir().join(format!(
        "sheaf_wp1_dataset_a_{}.bcsf",
        std::process::id()
    ));
    segment_from_values(&path, &values, 1, 2);
    let reader = open_segment(&path).expect("open Dataset A segment");
    let report = fiber_bridge::run_scan_kernels(&reader, 4).expect("scan kernels");
    let _ = std::fs::remove_file(&path);

    let expected_sum = naive_sum(&values);
    assert_eq!(report.cells, expected_cells);
    assert_eq!(report.scan_order.len(), expected_cells);
    let mut order = report.scan_order.clone();
    order.sort_unstable();
    assert_eq!(order, (0..expected_cells).collect::<Vec<usize>>());
    assert!(report.scan_workers >= 1);
    assert!((report.fused_sum - expected_sum).abs() <= 1e-6 * (1.0 + expected_sum.abs()));
    assert!((report.parallel_sum - expected_sum).abs() <= 1e-6 * (1.0 + expected_sum.abs()));
}

#[test]
fn wp1_scan_kernels_match_naive_on_dataset_d() {
    let values: Vec<f32> = read_rows(&verification_data("bulk_lineitem.csv"))
        .iter()
        .map(|row| row[4].parse::<f64>().expect("bulk price") as f32)
        .collect();
    assert_eq!(values.len(), 10_000);
    let path = std::env::temp_dir().join(format!(
        "sheaf_wp1_dataset_d_{}.bcsf",
        std::process::id()
    ));
    segment_from_values(&path, &values, 3, 4);
    let reader = open_segment(&path).expect("open Dataset D segment");
    let report = fiber_bridge::run_scan_kernels(&reader, 4).expect("scan kernels");
    let _ = std::fs::remove_file(&path);

    let expected_sum = naive_sum(&values);
    assert_eq!(report.cells, values.len());
    assert_eq!(report.scan_order.len(), values.len());
    let mut order = report.scan_order.clone();
    order.sort_unstable();
    assert_eq!(order, (0..values.len()).collect::<Vec<usize>>());
    assert_eq!(report.scan_workers, 4);
    assert!((report.fused_sum - expected_sum).abs() <= 1e-6 * (1.0 + expected_sum.abs()));
    assert!((report.parallel_sum - expected_sum).abs() <= 1e-6 * (1.0 + expected_sum.abs()));
}

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n";

fn placed_program() -> String {
    let mut source = String::from(DDL);
    for (index, (time, bucket, size)) in [(0u64, 0u64, 2u64), (60, 1, 3)].iter().enumerate() {
        source.push_str(&format!(
            "INSERT HYPERCELL Tick({}) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: {time}, bucket: {bucket}, price: 10.0, size: {size} }} CONTINUOUS [1.0, 0.0];\n",
            1000 + index
        ));
    }
    source
}

#[test]
fn wp2_placed_query_uses_routing_sidecar_and_segment_lookup() {
    engine_bridge::initialize();
    let segment_path = std::env::temp_dir().join(format!(
        "sheaf_wp2_placed_{}.bcsf",
        std::process::id()
    ));
    let sidecar_path = segment_path.with_extension("partition");
    let _ = std::fs::remove_file(&segment_path);
    let _ = std::fs::remove_file(&sidecar_path);
    let mut builder = BcsfBuilder::new();
    let discrete = [0u8; 16];
    builder.push_slice(0, &[], &discrete, &[1.0, 0.0], &[]);
    for _ in 0..7 {
        builder.push_slice(1, &[0], &discrete, &[1.0, 0.0], &[]);
    }
    let reader = builder.finish();
    write_segment(&reader, &segment_path, 7, 99).expect("write placed segment");

    let dataset = QueryDataset::new(placed_program(), segment_path.clone(), 1);
    let query = "MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, SUM(t.size) };";
    let (report, placed) = execute_placed_report(query, &dataset).expect("placed query");
    let reference = topological::execute(&dataset.full_source(query)).expect("reference query");

    assert!(report.partitions >= 2, "partitions: {}", report.partitions);
    assert_eq!(report.routed_partitions.len(), report.partitions);
    for route in &report.routed_partitions {
        assert!(route.exact, "partition {} fell back to pinning", route.partition);
        assert!(route.core < 8, "route core {} outside host cores", route.core);
    }
    assert!(report.sidecar_bytes > 0);
    assert_eq!(report.sidecar_generation, 7);
    assert_eq!(report.sidecar_fingerprint, 99);
    assert!(sidecar_path.exists(), "partition sidecar must be persisted");
    assert_eq!(report.located_segment_index, 0);
    assert_eq!(report.first_local_cell, 0);
    assert_eq!(report.last_local_cell, 7);
    assert_eq!(report.scan_blocks, 8);
    assert!((report.fused_stalk_sum - 8.0).abs() < 1e-6);
    assert!((report.parallel_stalk_sum - 8.0).abs() < 1e-6);
    assert_eq!(placed.columns, reference.columns);
    assert_eq!(placed.rows, engine_bridge::output_to_engine(reference).rows);

    let _ = std::fs::remove_file(&segment_path);
    let _ = std::fs::remove_file(&sidecar_path);
}

#[test]
fn wp2_sidecar_mismatch_and_segment_lookup_errors_are_explicit() {
    let base = std::env::temp_dir().join(format!("sheaf_wp2_mismatch_{}", std::process::id()));
    let segment_a = base.with_extension("a.bcsf");
    let segment_b = base.with_extension("b.bcsf");
    let sidecar = base.with_extension("partition");
    let _ = std::fs::remove_file(&segment_a);
    let _ = std::fs::remove_file(&segment_b);
    let _ = std::fs::remove_file(&sidecar);
    segment_from_values(&segment_a, &[1.0, 2.0, 3.0, 4.0], 1, 2);
    segment_from_values(&segment_b, &[1.0, 2.0, 3.0, 4.0], 2, 2);

    let reader = open_segment(&segment_a).expect("open segment A");
    let partition = partition_reader(&reader, 8);
    persist_sidecar(&partition, &sidecar, &segment_a).expect("persist sidecar");
    let error = match load_verified_sidecar(&partition, &sidecar, &segment_b) {
        Ok(_) => panic!("a sidecar from another segment generation must fail"),
        Err(error) => error,
    };
    assert!(
        error.contains("generation/fingerprint mismatch"),
        "unexpected mismatch error: {error}"
    );

    let mut set = SegmentSet::new();
    set.push_segment(SegmentRef {
        path: segment_a.clone(),
        generation: 1,
        ncells: 4,
        src_fingerprint: 2,
    });
    let located = locate_cell(&set, 3).expect("locate the last real cell");
    assert_eq!(located.segment_index, 0);
    assert_eq!(located.local_cell, 3);
    let error = locate_cell(&set, 4).expect_err("an absent cell must fail");
    assert!(error.contains("outside the segment set"), "unexpected error: {error}");

    let _ = std::fs::remove_file(&segment_a);
    let _ = std::fs::remove_file(&segment_b);
    let _ = std::fs::remove_file(&sidecar);
}
