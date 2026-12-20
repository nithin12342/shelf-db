// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/distributed_lock.rs - distributed mutex gate (F30, G56).
//
// The distributed mutex depends on multi-host gluing agreement. Without a
// configured and tested multi-host cluster it returns an explicit Unsupported
// result with the named host cause. It never returns a fake acquisition from a
// single node.

use sheaf_runtime::consensus::host_transport;
use sheaf_runtime::consensus::{agree_multi_host, AgreementResult, BoundaryClaim};

/// Explicit result of one distributed mutex acquisition attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DistributedLock {
    Acquired { name: String, holder: String },
    Denied { residual: u64 },
    Unsupported { reason: String },
}

/// Acquire a distributed mutex through multi-host gluing agreement. Without a
/// cluster this returns `Unsupported` with the named host cause.
pub fn acquire_distributed_lock(
    name: &str,
    holder: &str,
) -> Result<DistributedLock, String> {
    if name.trim().is_empty() {
        return Err("lock name must not be empty".into());
    }
    if holder.trim().is_empty() {
        return Err("lock holder must not be empty".into());
    }
    let claims = [BoundaryClaim::new(holder, name, 1)];
    if let Err(reason) = host_transport::capability() {
        return Ok(DistributedLock::Unsupported { reason });
    }
    match agree_multi_host(&claims) {
        AgreementResult::Agreed { .. } => Ok(DistributedLock::Acquired {
            name: name.to_owned(),
            holder: holder.to_owned(),
        }),
        AgreementResult::NoAgreement { residual, .. } => {
            Ok(DistributedLock::Denied { residual })
        }
        AgreementResult::Unsupported { reason } => {
            Ok(DistributedLock::Unsupported { reason })
        }
    }
}
