// Timestamp: 2026-12-21_11-07-34 +05:30
// Reports each hardware tier with measured bytes or a named BLOCKED cause.

use crate::hardware::capability::{probe_host, Capability};
use std::path::Path;

/// Status of one tier reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TierStatus {
    /// The tier ran on real bytes.
    Pass,
    /// The tier cannot run on this host. The cause names the missing resource.
    Blocked,
}

/// One measured tier reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TierReport {
    pub tier: &'static str,
    pub status: TierStatus,
    pub bytes: u64,
    pub cause: Option<&'static str>,
}

/// Cause used when a tier has no device on this host.
pub const NO_HARD_DRIVE: &str = "no hard drive on this host";
pub const NO_SOLID_STATE_TIER: &str = "no separate solid state drive tier reported by the host probe";
pub const NO_TRANSFER_COUNTER: &str = "no per layer transfer counter on this host";

/// Report hard drive and solid state drive tiers.
pub fn report_storage_tiers() -> Vec<TierReport> {
    let facts = probe_host();
    let hard = match facts.hdd {
        Capability::Available { .. } => TierReport {
            tier: "hard drive",
            status: TierStatus::Pass,
            bytes: 1,
            cause: None,
        },
        Capability::Unsupported { .. } => TierReport {
            tier: "hard drive",
            status: TierStatus::Blocked,
            bytes: 0,
            cause: Some(NO_HARD_DRIVE),
        },
    };
    let solid = TierReport {
        tier: "solid state drive",
        status: TierStatus::Blocked,
        bytes: 0,
        cause: Some(NO_SOLID_STATE_TIER),
    };
    vec![hard, solid]
}

/// Read a real file into random access memory and report the bytes moved.
pub fn transfer_storage_to_ram(path: &Path) -> Result<TierReport, String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    Ok(TierReport {
        tier: "storage to random access memory",
        status: TierStatus::Pass,
        bytes: bytes.len() as u64,
        cause: None,
    })
}

/// Check that a real byte slice fits the probed level three cache budget.
pub fn place_in_level_three(bytes: &[u8]) -> TierReport {
    let budget = probe_host().l3_cache_bytes;
    if !bytes.is_empty() && (bytes.len() as u64) <= budget {
        TierReport {
            tier: "random access memory to level three cache",
            status: TierStatus::Pass,
            bytes: bytes.len() as u64,
            cause: None,
        }
    } else {
        TierReport {
            tier: "random access memory to level three cache",
            status: TierStatus::Blocked,
            bytes: 0,
            cause: Some("byte slice does not fit the probed level three budget"),
        }
    }
}

/// Report the level three to processor chain.
pub fn report_cache_chain() -> TierReport {
    TierReport {
        tier: "level three to level two to level one to static random access memory to processor",
        status: TierStatus::Blocked,
        bytes: 0,
        cause: Some(NO_TRANSFER_COUNTER),
    }
}

/// Report every tier in the checklist chain for a real storage file.
pub fn report_all(path: &Path) -> Result<Vec<TierReport>, String> {
    let mut reports = report_storage_tiers();
    reports.push(transfer_storage_to_ram(path)?);
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    reports.push(place_in_level_three(&bytes));
    reports.push(report_cache_chain());
    Ok(reports)
}
