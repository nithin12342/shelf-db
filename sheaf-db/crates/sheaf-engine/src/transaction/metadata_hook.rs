// Timestamp: 2026-12-23_20-10-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// metadata_hook.rs - Thin coordinator interface connecting TxnManager commits
// to the lock-free DenseMetadataIndex without embedding locks, DAGs, or any
// HashMap fallback inside the metadata layer.

use super::manager::{CommitOutcome, Txn, TxnManager};

/// Callback invoked once per committed key after face-clock validation passes.
/// On `CommitOutcome::AbortedConflict`, this hook is never called.
pub trait MetadataCommitHook {
    fn on_commit(&mut self, key: u64, seq: u64) -> Result<(), String>;
}

/// Recording hook useful for tests and verification runners.
#[derive(Default, Debug)]
pub struct RecordedHook {
    pub committed: Vec<(u64, u64)>,
}

impl MetadataCommitHook for RecordedHook {
    fn on_commit(&mut self, key: u64, seq: u64) -> Result<(), String> {
        self.committed.push((key, seq));
        Ok(())
    }
}

impl TxnManager {
    /// Commit a transaction and notify `hook` only if validation succeeds.
    /// An aborted transaction never mutates metadata or calls `hook`.
    pub fn commit_with_hook<H: MetadataCommitHook>(
        &self,
        txn: Txn,
        hook: &mut H,
    ) -> Result<CommitOutcome, String> {
        let keys: Vec<u64> = txn.pending_keys();
        let outcome = self.commit(txn);
        match outcome {
            CommitOutcome::Committed { cells } => {
                let seq = self.current_seq();
                for key in keys {
                    hook.on_commit(key, seq)?;
                }
                Ok(CommitOutcome::Committed { cells })
            }
            CommitOutcome::AbortedConflict => Ok(CommitOutcome::AbortedConflict),
        }
    }
}
