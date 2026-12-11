// Timestamp: 2026-12-11_15-33-22 +05:30
// quorum.rs - architecture experiment D: intersection of boundary claims.
// remote: origin https://github.com/nithin12342/shelf-db.git
// branch: combined-stack-feature-improvement
// top commit: dd3cc1623765e58f84b8a6c68885c2aab95d51ea
//
// This is a new file. It does not register itself in consensus/mod.rs.
// The two registration lines needed in consensus/mod.rs are:
//   pub mod named;
//   pub mod quorum;
//
// Spec Pillar 7 forbids Raft voting loops. The rule here is sheaf gluing:
// named participants on one overlap must assert the same exact value.
// This is unanimity on a boundary cell, not a majority vote. There is no
// leader, no term, and no ballot. No distributed agreement is claimed.

use std::collections::{BTreeMap, BTreeSet};

use super::named::BoundaryClaim;

/// Explicit result of applying the intersection rule at one boundary cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntersectionResult {
    /// Exact discrete intersection exists among the named participants.
    Intersected {
        cell: String,
        value: i64,
        participants: Vec<String>,
    },
    /// Named participants assert different exact values. No gluing exists.
    Diverged {
        cell: String,
        residual: u64,
        distinct_values: usize,
    },
    /// The intersection cannot be established from the supplied claims.
    Insufficient {
        cell: String,
        have: usize,
        need: usize,
        reason: String,
    },
}

/// Aggregate of the intersection rule over a set of boundary claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuorumReport {
    /// Count of cells with an exact intersection.
    pub intersected: usize,
    /// Count of cells with divergent exact values.
    pub diverged: usize,
    /// Count of cells with no established intersection.
    pub insufficient: usize,
    /// Exact total of the minimal edits needed to reach unanimity.
    pub residual: u64,
}

/// Apply the intersection rule at one named boundary cell.
///
/// The participant set is made of distinct shard names. A participant that
/// asserts two different values at one cell is an explicit Insufficient
/// result. A cell with fewer than `min_participants` distinct participants is
/// also Insufficient. Two or more participants with one shared exact value
/// form an Intersected result. Divergence returns a positive residual that
/// equals the count of distinct values minus one.
pub fn intersect(
    cell: &str,
    claims: &[BoundaryClaim],
    min_participants: usize,
) -> IntersectionResult {
    let relevant: Vec<&BoundaryClaim> = claims.iter().filter(|c| c.cell == cell).collect();
    if relevant.is_empty() {
        return IntersectionResult::Insufficient {
            cell: cell.to_owned(),
            have: 0,
            need: min_participants,
            reason: "no named participant claims this cell".to_owned(),
        };
    }

    let mut by_participant: BTreeMap<&str, BTreeSet<i64>> = BTreeMap::new();
    for claim in &relevant {
        by_participant
            .entry(claim.shard.as_str())
            .or_default()
            .insert(claim.value);
    }

    for (participant, values) in &by_participant {
        if values.len() > 1 {
            return IntersectionResult::Insufficient {
                cell: cell.to_owned(),
                have: by_participant.len(),
                need: min_participants,
                reason: format!(
                    "named participant {participant} asserts {} different values at one cell",
                    values.len()
                ),
            };
        }
    }

    let have = by_participant.len();
    if have < min_participants {
        return IntersectionResult::Insufficient {
            cell: cell.to_owned(),
            have,
            need: min_participants,
            reason: "fewer named participants claim this cell than the rule requires".to_owned(),
        };
    }

    let mut values = BTreeSet::new();
    let mut participants = Vec::new();
    for (name, asserted) in by_participant {
        let value = asserted
            .iter()
            .next()
            .expect("each participant asserted one value");
        values.insert(*value);
        participants.push(name.to_owned());
    }

    if values.len() > 1 {
        return IntersectionResult::Diverged {
            cell: cell.to_owned(),
            residual: (values.len() - 1) as u64,
            distinct_values: values.len(),
        };
    }

    IntersectionResult::Intersected {
        cell: cell.to_owned(),
        value: *values.iter().next().expect("at least one value exists"),
        participants,
    }
}

/// Apply the intersection rule to each distinct cell in the claim set.
pub fn evaluate(claims: &[BoundaryClaim], min_participants: usize) -> QuorumReport {
    let mut cells: BTreeSet<&str> = BTreeSet::new();
    for claim in claims {
        cells.insert(claim.cell.as_str());
    }
    let mut report = QuorumReport {
        intersected: 0,
        diverged: 0,
        insufficient: 0,
        residual: 0,
    };
    for cell in cells {
        match intersect(cell, claims, min_participants) {
            IntersectionResult::Intersected { .. } => report.intersected += 1,
            IntersectionResult::Diverged { residual, .. } => {
                report.diverged += 1;
                report.residual += residual;
            }
            IntersectionResult::Insufficient { .. } => report.insufficient += 1,
        }
    }
    report
}
