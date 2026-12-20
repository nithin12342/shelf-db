// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/agreement.rs - local process transport and multi-host agreement
// gate (F13, F14, MF-13, DC-09).
//
// Boundary claims travel between local endpoints over the real process
// transport before local gluing agreement runs. The agreement rule is sheaf
// gluing intersection, not a Raft vote loop. Multi-host agreement is reported
// by the host transport and returns an explicit named Unsupported result when
// no cluster is configured.

use sheaf_runtime::consensus::host_transport;
use sheaf_runtime::consensus::quorum::{evaluate, intersect, IntersectionResult};
use sheaf_runtime::consensus::{
    agree_locally, send_claims, AgreementResult, BoundaryClaim, LocalPolicy, NamedShard,
    ProcessClaimServer,
};
use std::collections::{BTreeMap, BTreeSet};

/// Local gluing certificate with the boundary count and exact glued values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryCertificate {
    pub boundary_count: usize,
    pub rounds: usize,
    pub glued: BTreeMap<String, i64>,
}

/// Total agreement outcome for local gluing and the separate multi-host gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryAgreement {
    pub local: AgreementResult,
    pub certificate: Option<BoundaryCertificate>,
    pub conflicts: Vec<String>,
    pub boundary_count: usize,
    pub multi_host: AgreementResult,
}

fn round_trip_claims(claims: &[BoundaryClaim]) -> Result<Vec<BoundaryClaim>, String> {
    if claims.is_empty() {
        return Ok(Vec::new());
    }
    let server = ProcessClaimServer::bind("127.0.0.1:0")?;
    let addr = server.local_addr()?;
    let expected = claims.len();
    let handle = std::thread::spawn(move || server.accept_claims(expected));
    let send_result = send_claims(addr, claims);
    let received = handle
        .join()
        .map_err(|_| "claim server thread panicked".to_string())?;
    send_result?;
    received
}

/// Build boundary claims from the sections of named shards.
pub fn claims_from_shards(shards: &[NamedShard]) -> Vec<BoundaryClaim> {
    let mut claims = Vec::new();
    for shard in shards {
        for (cell, value) in &shard.sections {
            claims.push(BoundaryClaim::new(&shard.name, cell, *value));
        }
    }
    claims
}

/// Check local gluing agreement over real boundary claims after a process
/// transport round trip, and report the separate multi-host gate.
pub fn check_boundary_agreement(
    shards: &[NamedShard],
) -> Result<BoundaryAgreement, String> {
    let derived = claims_from_shards(shards);
    if derived.is_empty() {
        return Err("no boundary claims exist in the named shards".into());
    }
    let claims = round_trip_claims(&derived)?;
    if claims != derived {
        return Err("process transport claims differ from the derived claims".into());
    }

    let mut cell_names: BTreeSet<String> = BTreeSet::new();
    for claim in &claims {
        cell_names.insert(claim.cell.clone());
    }
    let boundary_count = cell_names.len();
    let policy = LocalPolicy { max_rounds: 8, max_local_shards: usize::MAX, min_participants: 2 };
    let quorum_report = evaluate(&claims, policy.min_participants);
    if quorum_report.intersected + quorum_report.diverged + quorum_report.insufficient
        != boundary_count
    {
        return Err("quorum report cell count does not match the boundary count".into());
    }

    let mut conflicts = Vec::new();
    let mut glued = BTreeMap::new();
    for cell in &cell_names {
        match intersect(cell, &claims, policy.min_participants) {
            IntersectionResult::Intersected { value, .. } => {
                glued.insert(cell.clone(), value);
            }
            IntersectionResult::Diverged { .. } | IntersectionResult::Insufficient { .. } => {
                conflicts.push(cell.clone());
            }
        }
    }
    if (quorum_report.residual != 0 || quorum_report.insufficient != 0) && conflicts.is_empty() {
        return Err("quorum report shows disagreement but no conflict cell exists".into());
    }

    let local = agree_locally(shards, &claims, policy);
    let certificate = match &local {
        AgreementResult::Agreed { rounds, glued_cells } => {
            if *glued_cells != boundary_count {
                return Err(format!(
                    "local agreement glued {glued_cells} cells but the input has {boundary_count} boundaries"
                ));
            }
            if !conflicts.is_empty() {
                return Err("local agreement succeeded with conflicting boundary cells".into());
            }
            Some(BoundaryCertificate {
                boundary_count,
                rounds: *rounds,
                glued: glued.clone(),
            })
        }
        _ => None,
    };
    let multi_host = host_transport::agree_multi_host(&claims);
    Ok(BoundaryAgreement {
        local,
        certificate,
        conflicts,
        boundary_count,
        multi_host,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sheaf_runtime::consensus::host_transport::REASON;

    #[test]
    fn local_boundary_agree_and_multi_host_are_explicit() {
        let previous = std::env::var_os("SHEAF_MULTI_HOST_PEERS");
        std::env::remove_var("SHEAF_MULTI_HOST_PEERS");
        let mut left = NamedShard::local("shard-0");
        let mut right = NamedShard::local("shard-1");
        left.set("edge-1", 7);
        right.set("edge-1", 7);
        let result = check_boundary_agreement(&[left, right]).expect("agreement");
        assert_eq!(result.local, AgreementResult::Agreed { rounds: 1, glued_cells: 1 });
        assert_eq!(result.conflicts.len(), 0);
        assert_eq!(result.certificate.as_ref().map(|c| c.boundary_count), Some(1));
        assert_eq!(
            result.multi_host,
            AgreementResult::Unsupported { reason: REASON.to_owned() }
        );
        if let Some(value) = previous {
            std::env::set_var("SHEAF_MULTI_HOST_PEERS", value);
        }
    }
}
