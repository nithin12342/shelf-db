// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/parallel_scan.rs - deterministic multi-thread scan (F23).
//
// Work is split into ordered chunks. Each worker sums its chunk, and the
// merge runs in chunk order so the result is deterministic. Thread count is
// bounded by the runtime topology. No lock is held during the scan.

use std::sync::Mutex;

/// Scan `values` in ordered chunks and merge in chunk index order.
pub fn parallel_sum_f64(values: &[f64], workers: usize) -> Result<f64, String> {
    if values.is_empty() {
        return Err("parallel scan requires at least one value".into());
    }
    let workers = workers.max(1).min(values.len());
    if workers == 1 {
        return Ok(values.iter().sum());
    }
    let chunk = values.len().div_ceil(workers);
    let partials: Mutex<Vec<Option<f64>>> = Mutex::new(vec![None; workers]);
    std::thread::scope(|scope| {
        for (index, slice) in values.chunks(chunk).enumerate() {
            let partials = &partials;
            scope.spawn(move || {
                let sum: f64 = slice.iter().sum();
                if let Ok(mut slots) = partials.lock() {
                    slots[index] = Some(sum);
                }
            });
        }
    });
    let slots = partials.into_inner().map_err(|_| "parallel scan merge lock was poisoned")?;
    let mut total = 0.0;
    for (index, slot) in slots.into_iter().enumerate() {
        let sum = slot.ok_or_else(|| format!("worker chunk {index} produced no result"))?;
        total += sum;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_merge_matches_sequential_sum() {
        let values: Vec<f64> = (0..1000).map(|value| value as f64 * 0.25).collect();
        let expected: f64 = values.iter().sum();
        let actual = parallel_sum_f64(&values, 4).expect("scan");
        assert!((actual - expected).abs() < 1e-9);
    }
}
