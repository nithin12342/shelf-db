// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// ebpf/vfs_hook.rs - VFS event to policy decision adapter (F04).
//
// Converts one storage VFS event into a policy decision and a named reason.
// The hook is wired into the storage segment open path so every open sees the
// policy gate. The kernel attach remains behind LinuxBpfLoader.

use super::linux_loader::LinuxBpfLoader;
use super::loader_unsupported::Capability;
use super::policy::{Decision, RuleSet, VfsEvent};

/// The hook result for one VFS event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VfsHookDecision {
    pub event: VfsEvent,
    pub decision: Decision,
    pub reason: Option<String>,
}

/// Evaluate one event. A denial carries the named reason.
pub fn evaluate(policy: &RuleSet, event: &VfsEvent) -> VfsHookDecision {
    let loader = LinuxBpfLoader;
    let decision = loader.decide(policy, event);
    let reason = match decision {
        Decision::Allow => None,
        Decision::DenyProtected => Some("path matches a protected VFS prefix".into()),
        Decision::DenyReadOnly => Some("VFS policy denies writes".into()),
    };
    VfsHookDecision { event: event.clone(), decision, reason }
}

/// The real kernel loader capability on this host.
pub fn loader_capability() -> Capability {
    LinuxBpfLoader::capability()
}

/// Apply the hook to a path open operation. Allow returns Ok.
pub fn authorize_open(policy: &RuleSet, path: &str) -> Result<(), VfsHookDecision> {
    use super::policy::Op;
    let event = VfsEvent { op: Op::Read, path: path.to_owned() };
    let result = evaluate(policy, &event);
    if result.decision == Decision::Allow {
        Ok(())
    } else {
        Err(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ebpf::policy::Op;

    #[test]
    fn protected_prefix_denies_with_reason() {
        let policy = RuleSet { protected_prefixes: vec!["/archive".into()], read_only: false };
        let event = VfsEvent { op: Op::Read, path: "/archive/segment".into() };
        let result = evaluate(&policy, &event);
        assert_eq!(result.decision, Decision::DenyProtected);
        assert_eq!(result.reason.as_deref(), Some("path matches a protected VFS prefix"));
    }

    #[test]
    fn plain_segment_path_is_allowed() {
        let policy = RuleSet::default();
        assert!(authorize_open(&policy, "/data/segment.bcsf").is_ok());
    }
}
