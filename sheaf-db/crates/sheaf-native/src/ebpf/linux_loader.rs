// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// ebpf/linux_loader.rs - real eBPF loader capability boundary (F04).
//
// The loader reports Available only when a Linux BPF host can attach. All
// other platforms return the named Unsupported reason. The policy evaluation
// path stays pure Rust and works on every host.

use super::loader_unsupported::{Capability, LoaderError, REASON};
use super::policy::{Decision, RuleSet, VfsEvent, VfsPolicy};

/// The loader selected for a Linux BPF host.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxBpfLoader;

impl LinuxBpfLoader {
    /// Capability of the native eBPF loader on this host.
    pub fn capability() -> Capability {
        #[cfg(target_os = "linux")]
        {
            use std::path::Path;
            if !Path::new("/sys/fs/bpf").exists() {
                return Capability::Unsupported {
                    reason: "eBPF VFS interception requires a mounted BPF filesystem at /sys/fs/bpf"
                        .into(),
                };
            }
            return Capability::Unsupported {
                reason: "eBPF loader object is not linked into the current host build".into(),
            };
        }
        #[cfg(not(target_os = "linux"))]
        {
            Capability::Unsupported { reason: REASON.to_owned() }
        }
    }

    /// Load and attach a BPF object. No silent success is possible.
    pub fn load(&self) -> Result<(), LoaderError> {
        match Self::capability() {
            Capability::Unsupported { reason } => Err(LoaderError::Unsupported { reason }),
            Capability::Available => Ok(()),
        }
    }

    /// Evaluate one VFS event through the pure policy port.
    pub fn decide(&self, policy: &RuleSet, event: &VfsEvent) -> Decision {
        policy.decide(event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ebpf::policy::Op;

    #[test]
    fn loader_reports_a_named_cause_on_this_host() {
        let capability = LinuxBpfLoader::capability();
        match capability {
            Capability::Unsupported { reason } => {
                assert!(reason.contains("eBPF") || reason.contains("BPF"));
                let error = LinuxBpfLoader.load().expect_err("no attach");
                assert_eq!(error, LoaderError::Unsupported { reason });
            }
            Capability::Available => {
                assert!(LinuxBpfLoader.load().is_ok());
            }
        }
    }

    #[test]
    fn policy_still_decides_protected_paths_locally() {
        let policy = RuleSet { protected_prefixes: vec!["/restricted".into()], read_only: true };
        let event = VfsEvent { op: Op::Write, path: "/restricted/wal".into() };
        assert_eq!(LinuxBpfLoader.decide(&policy, &event), Decision::DenyProtected);
        let write = VfsEvent { op: Op::Write, path: "/data/wal".into() };
        assert_eq!(LinuxBpfLoader.decide(&policy, &write), Decision::DenyReadOnly);
    }
}
