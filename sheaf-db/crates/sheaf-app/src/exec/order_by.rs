// Timestamp: 2026-12-06_17-52-02 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9d3b87e3d87c46d9f7e50847504037e1e287fe59
//
// order_by.rs - sort and slice the finished TQL row set (G01, G02, G03, G58).
//
// The scan keeps insertion order. This module applies ORDER BY and LIMIT to
// the finished QueryOutput. It reads the output column list that EMIT built,
// so a sort key is the same dotted path that EMIT produced. The sort is
// stable, so equal keys keep the insertion order. The slice is exact.

use crate::model::{QueryOutput, Result};
use crate::tql_eval::value;
use std::cmp::Ordering;

/// Apply the sort keys and the row window to a finished result.
///
/// `order_by` holds each dotted output path and its ascending flag.
/// `limit` holds the offset and the count. A missing key is an explicit error,
/// not a silent fallback to insertion order.
pub fn apply(
    out: &mut QueryOutput,
    order_by: &[(Vec<String>, bool)],
    limit: Option<(usize, usize)>,
) -> Result<()> {
    if !order_by.is_empty() {
        let mut keys = Vec::with_capacity(order_by.len());
        for (path, ascending) in order_by {
            let name = path.join(".");
            let index = out
                .columns
                .iter()
                .position(|column| column == &name)
                .ok_or_else(|| format!("ORDER BY column {name} is not an emitted column"))?;
            keys.push((index, *ascending));
        }
        // sort_by is stable. A failed comparison is reported after the sort.
        let mut failure: Option<String> = None;
        out.rows.sort_by(|left, right| {
            if failure.is_some() {
                return Ordering::Equal;
            }
            for (index, ascending) in &keys {
                match value::compare(&left[*index], &right[*index]) {
                    Ok(ordering) => {
                        let ordering = if *ascending {
                            ordering
                        } else {
                            ordering.reverse()
                        };
                        if ordering != Ordering::Equal {
                            return ordering;
                        }
                    }
                    Err(error) => {
                        failure = Some(error);
                        return Ordering::Equal;
                    }
                }
            }
            Ordering::Equal
        });
        if let Some(error) = failure {
            return Err(error);
        }
    }
    if let Some((offset, count)) = limit {
        if offset >= out.rows.len() {
            out.rows.clear();
        } else {
            let end = offset.saturating_add(count).min(out.rows.len());
            let windowed: Vec<_> = out.rows.drain(offset..end).collect();
            out.rows = windowed;
        }
    }
    out.stats.output_rows = out.rows.len();
    Ok(())
}
