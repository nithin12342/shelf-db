// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/wal_replication.rs - XOR delta WAL frames with shard recovery (F07, F11, F12).

use super::wal::replay;
use super::wal_backend::WalBackend;
use super::wal_shard_header::WalShardHeader;
use sheaf_runtime::replication::{SectionDelta, SectionState};
use std::path::Path;

/// Append one XOR section delta as a shard-identified WAL record.
pub fn append_delta(wal: &mut WalBackend, shard_id: u64, delta: &SectionDelta) -> Result<(), String> {
    let framed = WalShardHeader::frame(shard_id, delta.cell_id, delta.sequence, &delta.xor_patch)?;
    wal.append(&framed).map_err(|e| format!("WAL append failed: {e}"))?;
    wal.flush().map_err(|e| format!("WAL flush failed: {e}"))
}

/// The result of replaying one shard's WAL.
#[derive(Clone, Debug)]
pub struct ShardWalReplay {
    pub shard_id: u64,
    pub applied_records: usize,
    pub last_sequence: u64,
    pub state: SectionState,
    pub rejected: Vec<String>,
    pub torn_tail: bool,
}

/// Replay every valid record for `expected_shard_id`. Duplicate or stale
/// sequences and records for another shard are rejected with a reason.
pub fn replay_shard_wal(path: &Path, expected_shard_id: u64) -> Result<ShardWalReplay, String> {
    let (records, torn_tail) = replay(path).map_err(|e| format!("WAL replay failed: {e}"))?;
    let mut state = SectionState::default();
    let mut last_sequence = 0u64;
    let mut applied_records = 0usize;
    let mut rejected = Vec::new();
    for record in records {
        let (header, payload) = match WalShardHeader::unframe(&record) {
            Ok(parts) => parts,
            Err(reason) => {
                rejected.push(reason);
                continue;
            }
        };
        if header.shard_id != expected_shard_id {
            rejected.push(format!(
                "record for shard {} rejected by shard {expected_shard_id}",
                header.shard_id
            ));
            continue;
        }
        if header.sequence == 0 || header.sequence <= last_sequence {
            rejected.push(format!(
                "duplicate or stale sequence {} at shard {expected_shard_id}",
                header.sequence
            ));
            continue;
        }
        state.apply(&SectionDelta::new(header.sequence, header.cell_id, payload.to_vec()));
        last_sequence = header.sequence;
        applied_records += 1;
    }
    Ok(ShardWalReplay {
        shard_id: expected_shard_id,
        applied_records,
        last_sequence,
        state,
        rejected,
        torn_tail,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xor_deltas_replay_into_the_same_state() {
        let dir = std::env::temp_dir().join("sheaf_wal_replication_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("shard.wal");
        let _ = std::fs::remove_file(&path);
        let mut wal = WalBackend::open(&path).expect("open");
        let deltas = vec![
            SectionDelta::new(1, 10, vec![0b0000_1111]),
            SectionDelta::new(2, 10, vec![0b0011_0011]),
            SectionDelta::new(3, 11, vec![0xaa]),
        ];
        for delta in &deltas {
            append_delta(&mut wal, 5, delta).expect("append");
        }
        drop(wal);
        let replay = replay_shard_wal(&path, 5).expect("replay");
        let mut expected = SectionState::default();
        expected.apply_all(&deltas);
        assert_eq!(replay.applied_records, 3);
        assert_eq!(replay.last_sequence, 3);
        assert_eq!(replay.state.fingerprint(), expected.fingerprint());
        assert!(replay.rejected.is_empty());
        let _ = std::fs::remove_file(&path);
    }
}
