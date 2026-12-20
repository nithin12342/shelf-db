// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/fma_scan.rs - production wiring for the FMA scan kernel (F22).

/// Which kernel path serves a fused sum on this host.
pub fn kernel_path() -> &'static str {
    sheaf_kernel::simd::fma_scan::path_name()
}

/// Fused column sum sum(a[i] * (1 - b[i])) over real float slabs.
pub fn fused_column_sum(a: &[f32], b: &[f32]) -> Result<f64, String> {
    if a.len() != b.len() {
        return Err(format!("column lengths differ: {} and {}", a.len(), b.len()));
    }
    if a.is_empty() {
        return Err("fused scan requires at least one row".into());
    }
    Ok(sheaf_kernel::simd::fma_scan::fused_sum_columns(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fused_sum_matches_input_arithmetic() {
        let a = [10.0f32, 20.0, 30.0];
        let b = [0.0f32, 0.5, 1.0];
        let expected: f64 = a.iter().zip(b.iter()).map(|(x, y)| *x as f64 * (1.0 - *y as f64)).sum();
        let actual = fused_column_sum(&a, &b).expect("scan");
        assert!((actual - expected).abs() < 1e-9);
    }
}
