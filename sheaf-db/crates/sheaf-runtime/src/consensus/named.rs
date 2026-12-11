// Timestamp: 2026-12-11_15-33-22 +05:30
// named.rs - architecture experiment D: local named-shard sheaf gluing.
// remote: origin https://github.com/nithin12342/shelf-db.git
// branch: combined-stack-feature-improvement
// top commit: dd3cc1623765e58f84b8a6c68885c2aab95d51ea
//
// This is a new file. It does not register itself in consensus/mod.rs.
// The two registration lines needed in consensus/mod.rs are:
//   pub mod named;
//   pub mod quorum;
//
// Spec Pillar 7 forbids Raft voting loops. This module glues named
// participants on a nerve. There is no leader, no term, and no vote.
// Agreement here is always LOCAL. This module does not claim distributed
// agreement and returns Unsupported for multi-host cases.

use std::collections::{BTreeMap, BTreeSet};

use super::quorum::{intersect, IntersectionResult};

/// A named participant and its exact discrete sections on named cells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedShard {
    /// Identifier of this participant. It is a name, not a vote.
    pub name: String,
    /// Host that owns this shard. Only the local host is in scope here.
    pub host: String,
    /// Cell to exact integer section value. No tolerance is used.
    pub sections: BTreeMap<String, i64>,
}

impl NamedShard {
    /// Build a local shard with no sections.
    pub fn local(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            host: "local".to_owned(),
            sections: BTreeMap::new(),
        }
    }

    /// Set one exact discrete section. Equality uses the integer value.
    pub fn set(&mut self, cell: impl Into<String>, value: i64) {
        self.sections.insert(cell.into(), value);
    }
}

/// One named participant's exact claim on one shared boundary cell.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BoundaryClaim {
    /// Name of the participant that made this claim.
    pub shard: String,
    /// Shared boundary cell, which is an overlap in the nerve.
    pub cell: String,
    /// Exact discrete value asserted at that cell.
    pub value: i64,
}

impl BoundaryClaim {
    /// Build a claim from a participant name, a cell, and an exact value.
    pub fn new(shard: &str, cell: &str, value: i64) -> Self {
        Self {
            shard: shard.to_owned(),
            cell: cell.to_owned(),
            value,
        }
    }
}

/// One bounded observation pass over the boundary claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GluingRound {
    /// Zero-based index of this pass.
    pub index: usize,
    /// Count of claims observed in this pass.
    pub claims_seen: usize,
    /// Cells whose named participants intersected exactly, with the value.
    pub glued: BTreeMap<String, i64>,
    /// Exact count of cells that did not intersect. Zero means local gluing.
    pub residual: u64,
}

/// Explicit outcome of a local gluing session.
/// No outcome claims a distributed agreement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgreementResult {
    /// LOCAL agreement on a connected nerve. No distributed claim.
    Agreed { rounds: usize, glued_cells: usize },
    /// Non-convergence. The residual is the exact count of unglued cells.
    NoAgreement { residual: u64, rounds: usize },
    /// The case is outside the local scope. No result is invented.
    Unsupported { reason: String },
}

/// Bounds for one local gluing session. Callers supply explicit limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalPolicy {
    /// Maximum number of observation passes.
    pub max_rounds: usize,
    /// Maximum number of named shards in the local scope.
    pub max_local_shards: usize,
    /// Minimum number of named participants on a boundary cell.
    pub min_participants: usize,
}

impl Default for LocalPolicy {
    fn default() -> Self {
        Self {
            max_rounds: 8,
            max_local_shards: usize::MAX,
            min_participants: 2,
        }
    }
}

/// Group claims by boundary cell without dropping duplicate participants.
fn boundary_cells(claims: &[BoundaryClaim]) -> BTreeMap<String, Vec<BoundaryClaim>> {
    let mut grouped: BTreeMap<String, Vec<BoundaryClaim>> = BTreeMap::new();
    for claim in claims {
        grouped
            .entry(claim.cell.clone())
            .or_default()
            .push(claim.clone());
    }
    grouped
}

/// Follow a union-find parent map to its root.
fn find_root(parent: &BTreeMap<String, String>, node: &str) -> String {
    let mut current = node.to_owned();
    while let Some(next) = parent.get(&current).cloned() {
        if next == current {
            break;
        }
        current = next;
    }
    current
}

/// True when the named shards form one connected nerve over boundary cells.
/// A cell joins shards only when at least two named participants claim it.
pub fn nerve_is_connected(shards: &[NamedShard], claims: &[BoundaryClaim]) -> bool {
    if shards.is_empty() {
        return false;
    }
    let names: BTreeSet<String> = shards.iter().map(|shard| shard.name.clone()).collect();
    let mut parent: BTreeMap<String, String> = names
        .iter()
        .map(|name| (name.clone(), name.clone()))
        .collect();

    for cell_claims in boundary_cells(claims).values() {
        let participants: BTreeSet<&str> = cell_claims
            .iter()
            .map(|claim| claim.shard.as_str())
            .filter(|name| names.contains(*name))
            .collect();
        let ordered: Vec<&str> = participants.into_iter().collect();
        for pair in ordered.windows(2) {
            let left = find_root(&parent, pair[0]);
            let right = find_root(&parent, pair[1]);
            if left != right {
                parent.insert(left, right);
            }
        }
    }

    let mut roots = names.iter().map(|name| find_root(&parent, name));
    let first = roots.next().expect("at least one shard exists");
    roots.all(|root| root == first)
}

/// Run bounded observation passes over the boundary claims.
/// Every boundary cell must have an exact intersection. Discrete equality
/// cannot repair a divergent overlap, so a divergent cell keeps a positive
/// residual in every pass. An empty or invalid scope returns an Err.
pub fn gluing_rounds(
    claims: &[BoundaryClaim],
    policy: LocalPolicy,
) -> Result<Vec<GluingRound>, String> {
    if policy.max_rounds == 0 {
        return Err("the round limit must be positive".to_owned());
    }
    if policy.min_participants == 0 {
        return Err("the participant minimum must be positive".to_owned());
    }
    let cells = boundary_cells(claims);
    if cells.is_empty() {
        return Err("no boundary cells exist; the nerve has no overlaps".to_owned());
    }

    let mut rounds = Vec::new();
    for index in 0..policy.max_rounds {
        let mut glued: BTreeMap<String, i64> = BTreeMap::new();
        let mut residual = 0u64;
        let mut insufficient: Vec<String> = Vec::new();
        for (cell, cell_claims) in &cells {
            match intersect(cell, cell_claims, policy.min_participants) {
                IntersectionResult::Intersected { value, .. } => {
                    glued.insert(cell.clone(), value);
                }
                IntersectionResult::Diverged { residual: amount, .. } => {
                    residual += amount;
                }
                IntersectionResult::Insufficient { reason, .. } => {
                    insufficient.push(reason);
                }
            }
        }
        if !insufficient.is_empty() {
            return Err(insufficient.join("; "));
        }
        rounds.push(GluingRound {
            index,
            claims_seen: claims.len(),
            glued,
            residual,
        });
        if residual == 0 {
            break;
        }
    }
    Ok(rounds)
}

/// Run local gluing on named shards. This function never claims a
/// distributed agreement. Multi-host and too-many-shard cases are Unsupported.
pub fn agree_locally(
    shards: &[NamedShard],
    claims: &[BoundaryClaim],
    policy: LocalPolicy,
) -> AgreementResult {
    if shards.is_empty() {
        return AgreementResult::Unsupported {
            reason: "no named shards were supplied".to_owned(),
        };
    }

    let mut hosts = BTreeSet::new();
    let mut names = BTreeSet::new();
    for shard in shards {
        hosts.insert(shard.host.clone());
        names.insert(shard.name.clone());
    }
    if hosts.len() > 1 {
        return AgreementResult::Unsupported {
            reason: format!(
                "multi-host agreement is unsupported ({} hosts); no distributed result is claimed",
                hosts.len()
            ),
        };
    }
    if names.len() > policy.max_local_shards {
        return AgreementResult::Unsupported {
            reason: format!(
                "{} named shards exceed the local scope limit of {}",
                names.len(),
                policy.max_local_shards
            ),
        };
    }

    let rounds = match gluing_rounds(claims, policy) {
        Ok(rounds) => rounds,
        Err(reason) => return AgreementResult::Unsupported { reason },
    };
    let last = rounds
        .last()
        .expect("gluing_rounds returns at least one round");
    if last.residual == 0 {
        AgreementResult::Agreed {
            rounds: rounds.len(),
            glued_cells: last.glued.len(),
        }
    } else {
        // Every non-convergence is explicit. Never return Ok(max_rounds).
        AgreementResult::NoAgreement {
            residual: last.residual,
            rounds: rounds.len(),
        }
    }
}
