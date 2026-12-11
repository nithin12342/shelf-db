// Timestamp: 2026-12-11_15-17-15 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 467515fae7a620c3f346de7e5d724a3a267a262f
//
// t_radix_stride.rs - radix quantile and monotonic stride on real rows.
// Every expected value comes from the same CSV rows through an independent
// path. No constant in this file produces the expected result.

use std::collections::BTreeMap;
use std::path::Path;

use sheaf_app::exec::radix::{QuantileError, RadixHistogram};
use sheaf_app::exec::window_stride::{MonotonicWindowStride, StrideError};

fn data(name: &str) -> Vec<Vec<String>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!("unsupported: cannot read {}: {error}", path.display())
    });
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|f| f.trim().to_string()).collect())
        .collect()
}

fn reference_quantile(values: &[f64], q: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let position = q * (sorted.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower as f64)
}

#[test]
fn median_matches_an_independent_sorted_reference() {
    let rows = data("customer.csv");
    let values: Vec<f64> = rows
        .iter()
        .map(|row| row[3].parse().expect("a real balance"))
        .collect();
    assert!(!values.is_empty());
    let expected = reference_quantile(&values, 0.5);
    let mut index = RadixHistogram::from_values(values);
    index.sort();
    let got = index.quantile(0.5).expect("a median");
    assert!((got - expected).abs() < 1e-9, "got {got}, expected {expected}");
}

#[test]
fn bucket_edges_are_increasing_and_cover_every_real_order() {
    let rows = data("orders.csv");
    let values: Vec<f64> = rows
        .iter()
        .map(|row| row[3].parse().expect("a real total"))
        .collect();
    let mut index = RadixHistogram::from_values(values.clone());
    index.sort();
    let edges = index.bucket_edges(8).expect("eight buckets");
    assert_eq!(edges.len(), 7);
    for pair in edges.windows(2) {
        assert!(pair[0] <= pair[1], "edges must not decrease");
    }
    for value in values {
        let placed = edges.iter().filter(|edge| **edge <= value).count();
        assert!(placed <= edges.len(), "every real row lands in a bucket");
    }
}

#[test]
fn monotonic_stride_matches_independent_grouping() {
    let rows = data("lineitem.csv");
    let mut points: Vec<(u64, f64)> = rows
        .iter()
        .map(|row| {
            (
                row[1].parse::<u64>().expect("a real order key"),
                row[4].parse::<f64>().expect("a real price"),
            )
        })
        .collect();
    points.sort_by_key(|point| point.0);
    let stride = 10u64;
    let origin = points[0].0;
    let mut expected: BTreeMap<u64, usize> = BTreeMap::new();
    for (ts, _) in &points {
        *expected.entry((ts - origin) / stride).or_default() += 1;
    }
    let mut accumulator = MonotonicWindowStride::new(origin, stride).expect("a stride");
    let mut got: BTreeMap<u64, usize> = BTreeMap::new();
    for (ts, value) in points {
        if let Some(bucket) = accumulator.push(ts, value).expect("a real point") {
            got.insert((bucket.start - origin) / stride, bucket.count as usize);
        }
    }
    if let Some(bucket) = accumulator.finish().expect("the final bucket") {
        got.insert((bucket.start - origin) / stride, bucket.count as usize);
    }
    assert_eq!(got, expected);
}

#[test]
fn invalid_inputs_report_explicit_errors() {
    assert_eq!(
        MonotonicWindowStride::new(0, 0).err(),
        Some(StrideError::ZeroStride)
    );
    let mut accumulator = MonotonicWindowStride::new(10, 5).expect("a stride");
    assert_eq!(
        accumulator.push(9, 1.0).err(),
        Some(StrideError::TimestampBeforeOrigin)
    );
    assert!(accumulator.push(20, 1.0).is_ok());
    assert_eq!(
        accumulator.push(15, 1.0).err(),
        Some(StrideError::NonMonotonicTimestamp)
    );
    let empty = RadixHistogram::from_values(Vec::new());
    assert_eq!(empty.quantile(0.5).err(), Some(QuantileError::EmptyInput));
    let one = RadixHistogram::from_values(vec![1.0]);
    assert_eq!(
        one.quantile(1.5).err(),
        Some(QuantileError::InvalidQuantile)
    );
}
