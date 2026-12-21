// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/partition_clause.rs - declarative range, hash, and time partition
// routing for G50. The clause uses the same PartitionSpec that storage
// persists, so routing and stored metadata agree.

use sheaf_storage::lsp::partition_spec::PartitionSpec;

/// One partition assignment for a row value.
#[derive(Clone, Debug, PartialEq)]
pub struct Assignment {
    pub partition: usize,
    pub spec: PartitionSpec,
}

/// Assign one row's partition key to a partition index through the spec.
pub fn assign(spec: &PartitionSpec, key: &str) -> Result<Assignment, String> {
    Ok(Assignment { partition: spec.route(key)?, spec: spec.clone() })
}

/// Group row indices by their assigned partition.
pub fn route_rows(
    spec: &PartitionSpec,
    keys: &[String],
) -> Result<Vec<Vec<usize>>, String> {
    let mut buckets = vec![Vec::new(); spec.partition_count()];
    for (index, key) in keys.iter().enumerate() {
        let partition = spec.route(key)?;
        buckets
            .get_mut(partition)
            .ok_or_else(|| format!("partition {partition} is outside the spec"))?
            .push(index);
    }
    Ok(buckets)
}
