// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/recovery.rs - shard WAL recovery and replicated write recovery
// (F07, F12, DC-08).
//
// Writes are replicated as section deltas over the real loopback TCP adapter.
// Each side records the deltas in its own shard WAL and replays them through
// the shard identity and sequence checks. The recovered statements build the
// production TQL program that the local executor runs.

use super::manifest::read_manifest;
use super::replication;
use crate::query::fiber_bridge;
use crate::query::model::QueryOutput;
use sheaf_runtime::replication::{SectionDelta, SectionState};
use sheaf_storage::lsp::wal_backend::WalBackend;
use sheaf_storage::lsp::wal_replication::{append_delta, replay_shard_wal};
use std::path::{Path, PathBuf};

/// Configuration for one replicated write recovery run.
#[derive(Clone, Debug)]
pub struct RecoveryConfig {
    pub shard_id: u64,
    pub sender_wal: PathBuf,
    pub receiver_wal: PathBuf,
    pub program: String,
    pub query: String,
}

/// Report of one replication and recovery run, including backend fallback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryReport {
    pub shard_id: u64,
    pub transferred: usize,
    pub sender_applied: usize,
    pub receiver_applied: usize,
    pub sender_last_sequence: u64,
    pub receiver_last_sequence: u64,
    pub sender_fingerprint: String,
    pub receiver_fingerprint: String,
    pub matched_baseline: bool,
    pub sender_backend_fallback: Option<String>,
    pub receiver_backend_fallback: Option<String>,
}

/// State recovered from one shard manifest and one shard WAL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveredShard {
    pub shard_id: u64,
    pub manifest_generation: u64,
    pub ghost_count: usize,
    pub applied_records: usize,
    pub last_sequence: u64,
    pub rejected: Vec<String>,
    pub torn_tail: bool,
    pub state_fingerprint: String,
}

fn fingerprint_hex(state: &SectionState) -> String {
    state.fingerprint().to_hex().to_string()
}

fn append_and_replay(
    wal_path: &Path,
    shard_id: u64,
    deltas: &[SectionDelta],
) -> Result<(sheaf_storage::lsp::wal_replication::ShardWalReplay, Option<String>), String> {
    if let Some(parent) = wal_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("{parent:?}: {e}"))?;
        }
    }
    let mut wal = WalBackend::open(wal_path).map_err(|e| format!("{wal_path:?}: {e}"))?;
    let report = wal.report().clone();
    let fallback = if report.fallback_used {
        Some(report.fallback_reason.unwrap_or_else(|| {
            "WAL backend reported a fallback without a named reason".into()
        }))
    } else {
        None
    };
    for delta in deltas {
        append_delta(&mut wal, shard_id, delta)?;
    }
    drop(wal);
    let replay = replay_shard_wal(wal_path, shard_id)?;
    if !replay.rejected.is_empty() {
        return Err(format!(
            "shard {shard_id} WAL replay rejected records: {:?}",
            replay.rejected
        ));
    }
    if replay.torn_tail {
        return Err(format!("shard {shard_id} WAL has a torn tail after a clean flush"));
    }
    Ok((replay, fallback))
}

fn decode_statements(deltas: &[SectionDelta]) -> Result<Vec<String>, String> {
    deltas
        .iter()
        .map(|delta| {
            String::from_utf8(delta.xor_patch.clone())
                .map_err(|e| format!("delta {} payload is not UTF-8: {e}", delta.sequence))
        })
        .collect()
}

fn build_source(program: &str, statements: &[String], query: &str) -> String {
    let mut source = String::from(program);
    if !source.is_empty() && !source.ends_with('\n') {
        source.push('\n');
    }
    for statement in statements {
        source.push_str(statement.trim_end());
        source.push('\n');
    }
    source.push_str(query);
    source
}

/// Replicate writes over loopback TCP, write both shard WALs, replay both
/// WALs, rebuild the program from the recovered write batch, and execute it
/// through the production bridge.
pub fn replicate_and_recover_report(
    config: &RecoveryConfig,
    writes: &[SectionDelta],
) -> Result<(RecoveryReport, QueryOutput), String> {
    if writes.is_empty() {
        return Err("the write batch must not be empty".into());
    }
    let original_statements = decode_statements(writes)?;
    let mut baseline = SectionState::default();
    baseline.apply_all(writes);
    let baseline_fingerprint = fingerprint_hex(&baseline);

    let outcome = replication::exchange_over_local_tcp(writes)?;
    let recovered_statements = decode_statements(&outcome.received)?;
    if recovered_statements != original_statements {
        return Err("recovered write statements differ from the original write batch".into());
    }

    let (sender_replay, sender_fallback) =
        append_and_replay(&config.sender_wal, config.shard_id, writes)?;
    let (receiver_replay, receiver_fallback) =
        append_and_replay(&config.receiver_wal, config.shard_id, &outcome.received)?;

    let sender_fp = fingerprint_hex(&sender_replay.state);
    let receiver_fp = fingerprint_hex(&receiver_replay.state);
    if sender_fp != baseline_fingerprint || receiver_fp != baseline_fingerprint {
        return Err(format!(
            "recovered WAL state mismatch: baseline {baseline_fingerprint}, sender {sender_fp}, receiver {receiver_fp}"
        ));
    }
    let expected_last = writes
        .iter()
        .map(|delta| delta.sequence)
        .max()
        .ok_or("the write batch has no sequence")?;
    if sender_replay.last_sequence != expected_last || receiver_replay.last_sequence != expected_last {
        return Err(format!(
            "recovered sequence mismatch: expected {expected_last}, sender {}, receiver {}",
            sender_replay.last_sequence, receiver_replay.last_sequence
        ));
    }

    let source = build_source(&config.program, &recovered_statements, &config.query);
    let output = fiber_bridge::execute_fiber_plan(&source)?;
    let report = RecoveryReport {
        shard_id: config.shard_id,
        transferred: outcome.acknowledged.len(),
        sender_applied: sender_replay.applied_records,
        receiver_applied: receiver_replay.applied_records,
        sender_last_sequence: sender_replay.last_sequence,
        receiver_last_sequence: receiver_replay.last_sequence,
        sender_fingerprint: sender_fp,
        receiver_fingerprint: receiver_fp,
        matched_baseline: true,
        sender_backend_fallback: sender_fallback,
        receiver_backend_fallback: receiver_fallback,
    };
    Ok((report, output))
}

/// Direct recovery output for DC-08: the production query output after the
/// replicated write batch and both WAL replays.
pub fn replicate_and_recover(
    config: &RecoveryConfig,
    writes: &[SectionDelta],
) -> Result<QueryOutput, String> {
    let (_report, output) = replicate_and_recover_report(config, writes)?;
    Ok(output)
}

/// Recover one shard from a persisted manifest and its shard WAL.
pub fn recover_shard(
    manifest_path: &Path,
    wal_path: &Path,
    shard_id: u64,
) -> Result<RecoveredShard, String> {
    let manifest = read_manifest(manifest_path)?;
    let shard = manifest
        .shards
        .iter()
        .find(|shard| shard.id as u64 == shard_id)
        .ok_or_else(|| format!("manifest has no shard with id {shard_id}"))?;
    let replay = replay_shard_wal(wal_path, shard_id)?;
    Ok(RecoveredShard {
        shard_id,
        manifest_generation: manifest.generation,
        ghost_count: shard.ghosts.len(),
        applied_records: replay.applied_records,
        last_sequence: replay.last_sequence,
        rejected: replay.rejected,
        torn_tail: replay.torn_tail,
        state_fingerprint: fingerprint_hex(&replay.state),
    })
}
