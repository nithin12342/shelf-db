// Timestamp: 2026-12-21_13-14-30 +05:30
// Leader lease, quorum configuration, and two-phase commit.

use std::collections::BTreeMap;

use super::Row;

// ---------------------------------------------------------------------------
// 1. Leader lease
// ---------------------------------------------------------------------------

/// Named cause for an expired leader lease.
pub const LEASE_EXPIRED: &str = "leader lease expired";

/// A leader lease with a term, an owner, and an expiry tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderLease {
    pub term: u64,
    pub owner: u32,
    pub expiry_tick: u64,
}

/// Named lease errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeaseError {
    /// The lease expired before the request tick.
    Expired { tick: u64, expiry: u64 },
    /// The caller is not the lease owner.
    NotOwner { expected: u32, actual: u32 },
    /// The proposed term is older than the held term.
    StaleTerm { current: u64, proposed: u64 },
}

impl LeaseError {
    /// Return the stable cause name for this error.
    pub fn cause(&self) -> &'static str {
        match self {
            LeaseError::Expired { .. } => LEASE_EXPIRED,
            LeaseError::NotOwner { .. } => "leader lease owner mismatch",
            LeaseError::StaleTerm { .. } => "leader lease stale term",
        }
    }
}

impl LeaderLease {
    /// Create a lease.
    pub fn new(term: u64, owner: u32, expiry_tick: u64) -> Self {
        LeaderLease { term, owner, expiry_tick }
    }

    /// Return true when the lease is valid at the given tick.
    pub fn is_valid(&self, now: u64) -> bool {
        now < self.expiry_tick
    }

    /// Renew the lease. An expired lease returns `Expired`.
    pub fn renew(&mut self, now: u64, extension: u64) -> Result<u64, LeaseError> {
        if !self.is_valid(now) {
            return Err(LeaseError::Expired { tick: now, expiry: self.expiry_tick });
        }
        self.expiry_tick = now.saturating_add(extension);
        Ok(self.expiry_tick)
    }

    /// Move to a newer term under a new owner.
    pub fn acquire(&mut self, owner: u32, term: u64, now: u64, duration: u64) -> Result<(), LeaseError> {
        if term < self.term {
            return Err(LeaseError::StaleTerm { current: self.term, proposed: term });
        }
        self.term = term;
        self.owner = owner;
        self.expiry_tick = now.saturating_add(duration);
        Ok(())
    }

    /// Check that the caller owns a valid lease.
    pub fn check_owner(&self, owner: u32, now: u64) -> Result<(), LeaseError> {
        if !self.is_valid(now) {
            return Err(LeaseError::Expired { tick: now, expiry: self.expiry_tick });
        }
        if self.owner != owner {
            return Err(LeaseError::NotOwner { expected: self.owner, actual: owner });
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// 2. Quorum configuration
// ---------------------------------------------------------------------------

/// A quorum configuration with replication factor N and read/write quorums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuorumConfig {
    pub replication_factor: u32,
    pub read_quorum: u32,
    pub write_quorum: u32,
}

/// Named quorum errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuorumError {
    /// The replication factor is zero.
    EmptyReplication,
    /// A quorum is zero or exceeds the replication factor.
    QuorumOutOfRange { quorum: u32, replication_factor: u32 },
    /// The read and write quorums do not intersect: R + W <= N.
    NoIntersection { read: u32, write: u32, replication_factor: u32 },
}

impl QuorumError {
    /// Return the stable cause name for this error.
    pub fn cause(&self) -> &'static str {
        match self {
            QuorumError::EmptyReplication => "quorum replication factor is zero",
            QuorumError::QuorumOutOfRange { .. } => "quorum out of range",
            QuorumError::NoIntersection { .. } => "quorum sets do not intersect",
        }
    }
}

impl QuorumConfig {
    /// Validate a quorum configuration. Require R + W > N.
    pub fn new(replication_factor: u32, read_quorum: u32, write_quorum: u32) -> Result<Self, QuorumError> {
        if replication_factor == 0 {
            return Err(QuorumError::EmptyReplication);
        }
        for quorum in [read_quorum, write_quorum] {
            if quorum == 0 || quorum > replication_factor {
                return Err(QuorumError::QuorumOutOfRange { quorum, replication_factor });
            }
        }
        if read_quorum + write_quorum <= replication_factor {
            return Err(QuorumError::NoIntersection {
                read: read_quorum,
                write: write_quorum,
                replication_factor,
            });
        }
        Ok(QuorumConfig { replication_factor, read_quorum, write_quorum })
    }

    /// Return true when a read and a write quorum must share one replica.
    pub fn intersects(&self) -> bool {
        self.read_quorum + self.write_quorum > self.replication_factor
    }
}

// ---------------------------------------------------------------------------
// 5. Two-phase commit
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Prepared(Vec<Row>),
    Aborted(&'static str),
    Committed(Vec<Row>),
}

/// Named two-phase commit errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TxnError {
    /// The shard is not a participant.
    UnknownParticipant { shard: u32 },
    /// A participant aborted during prepare.
    ParticipantAborted { shard: u32, cause: &'static str },
    /// A participant was not prepared at commit time.
    NotPrepared { shard: u32 },
    /// The participant already committed.
    AlreadyCommitted { shard: u32 },
}

impl TxnError {
    /// Return the stable cause name for this error.
    pub fn cause(&self) -> &'static str {
        match self {
            TxnError::UnknownParticipant { .. } => "unknown transaction participant",
            TxnError::ParticipantAborted { .. } => "transaction participant aborted",
            TxnError::NotPrepared { .. } => "transaction participant not prepared",
            TxnError::AlreadyCommitted { .. } => "transaction participant already committed",
        }
    }
}

/// A two-phase commit coordinator over in-memory shard participants.
#[derive(Clone, Debug, Default)]
pub struct TwoPhaseCommit {
    participants: BTreeMap<u32, Phase>,
}

impl TwoPhaseCommit {
    /// Create a coordinator with the given shards. Each shard is idle.
    pub fn new(shards: &[u32]) -> Self {
        let mut participants = BTreeMap::new();
        for shard in shards {
            participants.insert(*shard, Phase::Idle);
        }
        TwoPhaseCommit { participants }
    }

    /// Prepare a shard with its staged rows. This does not apply the rows.
    pub fn prepare(&mut self, shard: u32, rows: Vec<Row>) -> Result<(), TxnError> {
        match self.participants.get_mut(&shard) {
            None => Err(TxnError::UnknownParticipant { shard }),
            Some(Phase::Committed(_)) => Err(TxnError::AlreadyCommitted { shard }),
            Some(Phase::Aborted(cause)) => {
                Err(TxnError::ParticipantAborted { shard, cause: *cause })
            }
            Some(phase) => {
                *phase = Phase::Prepared(rows);
                Ok(())
            }
        }
    }

    /// Abort a shard and drop its staged rows.
    pub fn abort(&mut self, shard: u32, cause: &'static str) -> Result<(), TxnError> {
        match self.participants.get_mut(&shard) {
            None => Err(TxnError::UnknownParticipant { shard }),
            Some(phase) => {
                *phase = Phase::Aborted(cause);
                Ok(())
            }
        }
    }

    /// Commit all participants. If one participant is not prepared, no row is applied.
    pub fn commit(&mut self) -> Result<usize, TxnError> {
        let mut failure = None;
        for (shard, phase) in &self.participants {
            match phase {
                Phase::Prepared(_) => {}
                Phase::Aborted(cause) => {
                    failure = Some(TxnError::ParticipantAborted { shard: *shard, cause: *cause });
                    break;
                }
                _ => {
                    failure = Some(TxnError::NotPrepared { shard: *shard });
                    break;
                }
            }
        }
        if let Some(error) = failure {
            for phase in self.participants.values_mut() {
                if matches!(phase, Phase::Prepared(_)) {
                    *phase = Phase::Idle;
                }
            }
            return Err(error);
        }
        let mut applied = 0;
        for phase in self.participants.values_mut() {
            if let Phase::Prepared(rows) = phase {
                applied += rows.len();
                *phase = Phase::Committed(std::mem::take(rows));
            }
        }
        Ok(applied)
    }

    /// Read the committed rows of a shard.
    pub fn read(&self, shard: u32) -> &[Row] {
        match self.participants.get(&shard) {
            Some(Phase::Committed(rows)) => rows,
            _ => &[],
        }
    }
}
