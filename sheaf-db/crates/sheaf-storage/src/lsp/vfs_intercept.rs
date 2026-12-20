// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/vfs_intercept.rs - storage boundary for the eBPF VFS policy (F04).

use sheaf_native::ebpf::{Capability, Decision, Op, RuleSet, UnsupportedLoader, VfsEvent, VfsPolicy};
use std::path::Path;

/// A VFS policy gate used before a segment file is opened.
#[derive(Clone, Debug, Default)]
pub struct VfsGate {
    policy: RuleSet,
}

/// Why a storage path was rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VfsDenied {
    pub path: String,
    pub decision: Decision,
    pub reason: String,
}

impl VfsGate {
    pub fn new(policy: RuleSet) -> Self {
        Self { policy }
    }

    /// Apply the policy to one path and operation.
    pub fn authorize(&self, op: Op, path: &Path) -> Result<(), VfsDenied> {
        let event = VfsEvent { op, path: path.to_string_lossy().into_owned() };
        match self.policy.decide(&event) {
            Decision::Allow => Ok(()),
            decision => Err(VfsDenied {
                path: event.path,
                decision,
                reason: match decision {
                    Decision::DenyProtected => "path matches a protected VFS prefix".into(),
                    Decision::DenyReadOnly => "VFS policy denies writes".into(),
                    Decision::Allow => unreachable!("allow was handled"),
                },
            }),
        }
    }

    /// The real kernel loader capability. On Windows this is Unsupported and
    /// the policy still runs locally as an explicit diagnostic decision.
    pub fn loader_capability() -> Capability {
        UnsupportedLoader::capability()
    }
}

/// Check one segment open against the default allow policy.
pub fn check_segment_open(path: &Path) -> Result<(), String> {
    VfsGate::default()
        .authorize(Op::Read, path)
        .map_err(|denied| format!("{}: {}", denied.path, denied.reason))
}
