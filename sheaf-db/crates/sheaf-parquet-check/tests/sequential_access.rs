// sheaf-parquet-check - integration test on the real customer Parquet file.
// Timestamp: 2026-12-21_11-07-34 +05:30 (Asia/Kolkata).
//
// The test calls the production path with a real local Parquet file and
// compares the observed count with metadata read through a different
// path: the Arrow reader inside the parquet crate.

use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use arrow::record_batch::RecordBatch;
use parquet::arrow::arrow_reader::{ArrowReaderMetadata, ParquetRecordBatchReaderBuilder};
use parquet::basic::Type;
use parquet::data_type::{DoubleType, Int32Type, Int64Type};
use parquet::file::writer::SerializedFileWriter;
use parquet::schema::types;

use sheaf_parquet_check::{
    arrow_field_count, read_sequential_report, ParquetCheckError, SequentialStatus,
};

/// Write a real Parquet file with three row groups in a temporary folder.
fn write_three_row_groups(path: &Path) {
    let schema = Arc::new(
        types::Type::group_type_builder("schema")
            .with_fields(vec![Arc::new(
                types::Type::primitive_type_builder("value", Type::INT32)
                    .with_repetition(parquet::basic::Repetition::REQUIRED)
                    .build()
                    .expect("schema field build failed"),
            )])
            .build()
            .expect("schema build failed"),
    );
    let file = File::create(path).expect("temp Parquet create failed");
    let mut writer = SerializedFileWriter::new(file, schema, Arc::new(Default::default()))
        .expect("Parquet writer build failed");

    for _ in 0..3 {
        let mut group = writer.next_row_group().expect("row group create failed");
        let mut column = group.next_column().expect("column slot absent").expect("column absent");
        column
            .typed::<Int32Type>()
            .write_batch(&[10, 20, 30, 40], None, None)
            .expect("column write failed");
        column.close().expect("column close failed");
        group.close().expect("row group close failed");
    }
    writer.close().expect("Parquet writer close failed");
}

/// Write real frozen customer rows into a Parquet file with one row group.
fn write_real_customer_parquet(path: &Path) {
    let csv = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean/customer.csv");
    let text = std::fs::read_to_string(&csv).expect("real customer CSV absent");
    let rows: Vec<Vec<String>> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|s| s.trim().to_owned()).collect())
        .collect();
    assert!(!rows.is_empty(), "customer CSV has no rows");

    let schema = Arc::new(
        types::Type::group_type_builder("schema")
            .with_fields(vec![
                Arc::new(
                    types::Type::primitive_type_builder("c_id", Type::INT64)
                        .with_repetition(parquet::basic::Repetition::REQUIRED)
                        .build()
                        .expect("id field build failed"),
                ),
                Arc::new(
                    types::Type::primitive_type_builder("c_balance", Type::DOUBLE)
                        .with_repetition(parquet::basic::Repetition::REQUIRED)
                        .build()
                        .expect("balance field build failed"),
                ),
            ])
            .build()
            .expect("schema build failed"),
    );
    let file = File::create(path).expect("real Parquet create failed");
    let mut writer = SerializedFileWriter::new(file, schema, Arc::new(Default::default()))
        .expect("Parquet writer build failed");
    let mut group = writer.next_row_group().expect("row group create failed");
    let ids: Vec<i64> = rows.iter().map(|r| r[0].parse().expect("id")).collect();
    let balances: Vec<f64> = rows.iter().map(|r| r[3].parse().expect("balance")).collect();
    let mut id_column = group.next_column().expect("id slot absent").expect("id column absent");
    id_column.typed::<Int64Type>().write_batch(&ids, None, None).expect("id write failed");
    id_column.close().expect("id close failed");
    let mut balance_column = group
        .next_column()
        .expect("balance slot absent")
        .expect("balance column absent");
    balance_column
        .typed::<DoubleType>()
        .write_batch(&balances, None, None)
        .expect("balance write failed");
    balance_column.close().expect("balance close failed");
    group.close().expect("row group close failed");
    writer.close().expect("Parquet writer close failed");
}

fn count_rows_in_batch(batch: &RecordBatch) -> usize {
    batch.num_rows()
}

#[test]
fn sequential_report_matches_independent_metadata() {
    let path = std::env::temp_dir().join(format!(
        "sheaf_parquet_check_customer_{}.parquet",
        std::process::id()
    ));
    write_real_customer_parquet(&path);
    assert!(path.is_file(), "generated Parquet absent: {}", path.display());

    let report = read_sequential_report(&path).expect("production sequential read failed");

    let file = File::open(&path).expect("fixture open failed for independent metadata");
    let independent = ArrowReaderMetadata::load(&file, Default::default())
        .expect("independent Arrow metadata load failed");
    let expected_rows = u64::try_from(independent.metadata().file_metadata().num_rows())
        .expect("metadata row count is negative");

    assert_eq!(report.observed_row_count, expected_rows);
    assert_eq!(report.metadata_row_count, expected_rows);
    assert!(expected_rows > 0, "fixture declared zero rows");
    println!(
        "OBSERVED rows={} row_groups={} offsets={:?} file_offsets_verified={}",
        report.observed_row_count,
        report.row_group_count,
        report.row_start_offsets,
        report.file_offsets_verified
    );
    assert_eq!(report.status, SequentialStatus::Verified);
    assert_eq!(report.row_group_count, report.row_start_offsets.len());
    assert!(report.row_group_count > 0, "production read no row groups");

    for pair in report.row_start_offsets.windows(2) {
        assert!(pair[1] > pair[0], "row offsets did not increase: {:?}", pair);
    }

    let reopened = File::open(&path).expect("fixture reopen failed for Arrow batch scan");
    let builder = ParquetRecordBatchReaderBuilder::try_new(reopened)
        .expect("Arrow batch reader build failed");
    let reader = builder.build().expect("Arrow batch reader build failed");
    let mut arrow_rows = 0usize;
    for batch in reader {
        let batch = batch.expect("Arrow batch decode failed");
        arrow_rows += count_rows_in_batch(&batch);
    }
    assert_eq!(arrow_rows as u64, expected_rows);
    assert_eq!(arrow_rows as u64, report.observed_row_count);

    let fields = arrow_field_count(&path).expect("Arrow field count failed");
    assert!(fields > 0, "fixture declared no Arrow fields");
}

#[test]
fn offsets_increase_across_multiple_row_groups() {
    let path = std::env::temp_dir().join(format!(
        "sheaf_parquet_check_multigroup_{}.parquet",
        std::process::id()
    ));
    write_three_row_groups(&path);

    let report = read_sequential_report(&path).expect("multi-group sequential read failed");
    assert!(
        report.row_group_count > 1,
        "fixture has only {} row group(s)",
        report.row_group_count
    );
    assert_eq!(report.row_group_count, report.row_start_offsets.len());
    assert_eq!(report.observed_row_count, report.metadata_row_count);
    assert_eq!(report.status, SequentialStatus::Verified);

    for pair in report.row_start_offsets.windows(2) {
        assert!(pair[1] > pair[0], "row offsets did not increase: {:?}", pair);
    }
    println!(
        "MULTI_GROUP rows={} row_groups={} offsets={:?}",
        report.observed_row_count, report.row_group_count, report.row_start_offsets
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn absent_file_returns_named_error() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("no_such_customer.parquet");
    match read_sequential_report(&path) {
        Err(ParquetCheckError::FileNotFound(returned)) => assert_eq!(returned, path),
        other => panic!("expected FileNotFound, got {:?}", other),
    }
}
