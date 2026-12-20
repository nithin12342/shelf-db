// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/partition_sidecar.rs - persisted partition sidecar loading (F27).

use sheaf_storage::bcsf::partition::Partition;
use sheaf_storage::bcsf::reader::BcsfReader;
use sheaf_storage::bcsf::segment::segment_meta;
use std::path::Path;

/// Persist the partition map beside a segment with its generation and fingerprint.
pub fn persist_sidecar(
    partition: &Partition,
    sidecar_path: &Path,
    segment_path: &Path,
) -> Result<(), String> {
    let (generation, fingerprint) = segment_meta(segment_path)?;
    partition.write_sidecar(sidecar_path, generation, fingerprint)
}

/// Load a sidecar and verify its generation and fingerprint against the segment.
pub fn load_verified_sidecar(
    partition: &Partition,
    sidecar_path: &Path,
    segment_path: &Path,
) -> Result<(Partition, u64, u64), String> {
    let (generation, fingerprint) = segment_meta(segment_path)?;
    let (loaded, sidecar_generation, sidecar_fingerprint) = Partition::read_sidecar(sidecar_path)?;
    if sidecar_generation != generation || sidecar_fingerprint != fingerprint {
        return Err(format!(
            "partition sidecar generation/fingerprint mismatch: sidecar {sidecar_generation}/{sidecar_fingerprint}, segment {generation}/{fingerprint}"
        ));
    }
    let _ = partition;
    Ok((loaded, sidecar_generation, sidecar_fingerprint))
}

/// The reader only validates that a sidecar belongs to the supplied segment.
pub fn sidecar_matches_segment(sidecar_path: &Path, segment_path: &Path) -> Result<bool, String> {
    let (generation, fingerprint) = segment_meta(segment_path)?;
    let (_partition, sidecar_generation, sidecar_fingerprint) =
        Partition::read_sidecar(sidecar_path)?;
    let _ = std::mem::size_of::<BcsfReader>();
    Ok(sidecar_generation == generation && sidecar_fingerprint == fingerprint)
}
