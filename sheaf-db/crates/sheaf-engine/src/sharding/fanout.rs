// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/fanout.rs - sharded query fan-out and deterministic row merge
// (F08, F09, MF-14, DC-07).
//
// The manifest assigns every dataset cell to one owner shard. Each shard runs
// the same TQL query over its own cells plus boundary copies needed by its
// hypercells. Boundary gluing runs before the merge. The merged rows are
// deduplicated and sorted by a total value order.

use super::glue::{conflict_cells, glue_manifest, ShardingConflict};
use crate::query::fiber_bridge;
use crate::query::model::{EngineRow, EngineValue, ExecutionStats, QueryDataset, QueryOutput};
use sheaf_vcs::sharding::ShardManifest;
use std::collections::{BTreeMap, HashSet};

/// Output of one sharded query execution.
#[derive(Clone, Debug, PartialEq)]
pub struct ShardQueryResult {
    pub output: QueryOutput,
    pub conflicts: Vec<ShardingConflict>,
    pub shards_executed: usize,
}

enum ParsedStatement {
    Ddl(String),
    Insert { id: u64, text: String, boundary_ids: Vec<u64> },
}

fn split_statements(program: &str) -> Vec<String> {
    let mut statements = Vec::new();
    let mut start = 0usize;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (index, ch) in program.char_indices() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active {
                quote = None;
            }
        } else if ch == '\'' || ch == '"' {
            quote = Some(ch);
        } else if ch == ';' {
            let piece = program[start..=index].trim();
            if !piece.is_empty() {
                statements.push(piece.to_owned());
            }
            start = index + 1;
        }
    }
    let tail = program[start..].trim();
    if !tail.is_empty() {
        statements.push(tail.to_owned());
    }
    statements
}

fn parse_id_group(text: &str) -> Option<u64> {
    let open = text.find('(')?;
    let rest = &text[open + 1..];
    let close = rest.find(')')?;
    rest[..close].trim().parse::<u64>().ok()
}

fn parse_boundary_ids(text: &str) -> Vec<u64> {
    let upper = text.to_ascii_uppercase();
    let Some(start) = upper.find("BOUNDARY") else {
        return Vec::new();
    };
    let tail = &text[start..];
    let Some(open) = tail.find('[') else {
        return Vec::new();
    };
    let rest = &tail[open + 1..];
    let Some(close) = rest.find(']') else {
        return Vec::new();
    };
    rest[..close]
        .split(',')
        .filter_map(|item| parse_id_group(item.trim()))
        .collect()
}

fn parse_statement(text: &str) -> ParsedStatement {
    let upper = text.to_ascii_uppercase();
    if upper.starts_with("INSERT CELL ") || upper.starts_with("INSERT HYPERCELL ") {
        if let Some(id) = parse_id_group(text) {
            return ParsedStatement::Insert {
                id,
                text: text.to_owned(),
                boundary_ids: parse_boundary_ids(text),
            };
        }
    }
    ParsedStatement::Ddl(text.to_owned())
}

fn reject_unsupported_query(query: &str) -> Result<(), String> {
    let upper = query.to_ascii_uppercase();
    let forbidden = [
        "GROUP BY", "HAVING", "ORDER BY", "LIMIT ", "AVG(", "SUM(", "COUNT(", "MIN(", "MAX(",
        "LAST(",
    ];
    for marker in forbidden {
        if upper.contains(marker) {
            return Err(format!(
                "sharded fan-out requires a plain row projection query; found {marker}"
            ));
        }
    }
    Ok(())
}

fn value_key(value: &EngineValue) -> RowKey {
    match value {
        EngineValue::Null => RowKey::Null,
        EngineValue::Bool(flag) => RowKey::Bool(*flag),
        EngineValue::Int(number) => RowKey::Int(*number),
        EngineValue::Float(number) => {
            let bits = number.to_bits();
            let ordered = if bits >> 63 == 0 { bits ^ (1 << 63) } else { !bits };
            RowKey::Float(ordered)
        }
        EngineValue::Text(text) => RowKey::Text(text.clone()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum RowKey {
    Null,
    Bool(bool),
    Int(i64),
    Float(u64),
    Text(String),
}

fn row_key(row: &EngineRow) -> Vec<RowKey> {
    row.iter().map(value_key).collect()
}

/// Execute a query across manifest shards, glue boundaries, and merge rows.
pub fn execute_sharded(
    manifest: &ShardManifest,
    query: &str,
    dataset: &QueryDataset,
) -> Result<ShardQueryResult, String> {
    if manifest.shards.is_empty() {
        return Err("the shard manifest has no shards".into());
    }
    reject_unsupported_query(query)?;
    let conflicts = glue_manifest(manifest);
    if !conflicts.is_empty() {
        let cells = conflict_cells(&conflicts);
        return Err(format!("boundary glue conflicts at cells {cells:?}"));
    }

    let statements: Vec<ParsedStatement> =
        split_statements(&dataset.program).iter().map(|text| parse_statement(text)).collect();
    let mut manifest_cells: HashSet<u64> = HashSet::new();
    for shard in &manifest.shards {
        manifest_cells.extend(shard.cells.iter().map(|cell| cell.id));
        manifest_cells.extend(shard.ghosts.iter().map(|ghost| ghost.cell.id));
    }
    for statement in &statements {
        if let ParsedStatement::Insert { id, .. } = statement {
            if !manifest_cells.contains(id) {
                return Err(format!(
                    "dataset cell id {id} is absent from the shard manifest"
                ));
            }
        }
    }

    let mut shard_outputs = Vec::with_capacity(manifest.shards.len());
    for shard in &manifest.shards {
        let owned_ids: HashSet<u64> = shard.cells.iter().map(|cell| cell.id).collect();
        let mut local_ids: HashSet<u64> = owned_ids.clone();
        local_ids.extend(shard.ghosts.iter().map(|ghost| ghost.cell.id));
        // Include boundary references of hypercells owned by this shard.
        let mut changed = true;
        while changed {
            changed = false;
            for statement in &statements {
                if let ParsedStatement::Insert { id, boundary_ids, .. } = statement {
                    if local_ids.contains(id) {
                        for boundary in boundary_ids {
                            if local_ids.insert(*boundary) {
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
        let mut local_program = String::new();
        for statement in &statements {
            match statement {
                ParsedStatement::Ddl(text) => {
                    local_program.push_str(text);
                    local_program.push('\n');
                }
                ParsedStatement::Insert { id, text, .. } => {
                    let is_hyper = text.to_ascii_uppercase().starts_with("INSERT HYPERCELL ");
                    let include = if is_hyper {
                        owned_ids.contains(id)
                    } else {
                        local_ids.contains(id)
                    };
                    if include {
                        local_program.push_str(text);
                        local_program.push('\n');
                    }
                }
            }
        }
        let source = format!("{local_program}{query}");
        let output = fiber_bridge::execute_fiber_plan(&source)?;
        shard_outputs.push((shard.id, output));
    }

    let columns = shard_outputs
        .first()
        .map(|(_, output)| output.columns.clone())
        .ok_or("no shard output exists")?;
    for (shard_id, output) in &shard_outputs {
        if output.columns != columns {
            return Err(format!(
                "shard {shard_id} columns {:?} differ from shard columns {columns:?}",
                output.columns
            ));
        }
    }

    let mut unique: BTreeMap<Vec<RowKey>, EngineRow> = BTreeMap::new();
    let mut affected = 0usize;
    let mut stats = ExecutionStats::default();
    let mut plan = Vec::new();
    for (shard_id, output) in &shard_outputs {
        affected += output.affected;
        stats.scanned_rows += output.stats.scanned_rows;
        stats.candidate_rows += output.stats.candidate_rows;
        stats.elapsed_us += output.stats.elapsed_us;
        for line in &output.plan {
            plan.push(format!("shard {shard_id}: {line}"));
        }
        for row in output.rows.iter().cloned() {
            unique.insert(row_key(&row), row);
        }
    }
    let rows: Vec<EngineRow> = unique.into_values().collect();
    stats.output_rows = rows.len();
    let output = QueryOutput {
        columns,
        rows,
        affected,
        tql: Some(dataset.full_source(query)),
        plan,
        stats,
    };
    Ok(ShardQueryResult {
        output,
        conflicts: Vec::new(),
        shards_executed: shard_outputs.len(),
    })
}
