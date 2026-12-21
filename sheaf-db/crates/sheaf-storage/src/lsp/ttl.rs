// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// lsp/ttl.rs - expiry field and retention sweeper for G51. Every retained or
// expired index comes from the stored expiry timestamp compared with the
// supplied clock value. No clock is read implicitly.

/// TTL policy: the expiry column index and the expiration instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TtlPolicy {
    pub expiry_column: usize,
    pub expire_at: i64,
}

/// Result of one sweep: retained row indices and expired row indices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SweepResult {
    pub retained: Vec<usize>,
    pub expired: Vec<usize>,
}

impl TtlPolicy {
    /// Sweep rows. A row expires when its expiry value is at or before
    /// `expire_at`. A missing expiry column value is retained.
    pub fn sweep(&self, rows: &[Vec<i64>]) -> SweepResult {
        let mut retained = Vec::new();
        let mut expired = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            match row.get(self.expiry_column) {
                Some(expiry) if *expiry <= self.expire_at => expired.push(index),
                _ => retained.push(index),
            }
        }
        SweepResult { retained, expired }
    }
}
