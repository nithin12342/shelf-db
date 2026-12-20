// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/capability.rs - host capability facts for the hardware tier (F15).
//
// Every fact is measured from the host or returned as an explicit
// Unsupported value with a named cause. No fact is inferred from a constant.

use std::sync::OnceLock;

/// What a host can provide for one hardware feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Capability {
    /// The feature is present. `detail` names the device or facility.
    Available { detail: String },
    /// The feature is absent. `reason` names the missing device or platform.
    Unsupported { reason: String },
}

impl Capability {
    pub fn is_available(&self) -> bool {
        matches!(self, Self::Available { .. })
    }

    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Unsupported { reason } => Some(reason.as_str()),
            Self::Available { .. } => None,
        }
    }

    pub fn detail(&self) -> Option<&str> {
        match self {
            Self::Available { detail } => Some(detail.as_str()),
            Self::Unsupported { .. } => None,
        }
    }
}

/// Measured host facts. The engine uses these values for tier planning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostFacts {
    pub platform: String,
    pub logical_cpus: usize,
    pub l1_cache_bytes: u64,
    pub l2_cache_bytes: u64,
    pub l3_cache_bytes: u64,
    pub dram_bytes: u64,
    pub nvme: Capability,
    pub hdd: Capability,
    pub rdma: Capability,
    pub cuda: Capability,
    pub io_uring: Capability,
    pub huge_pages: Capability,
}

/// The probe port. A platform adapter measures one HostFacts value.
pub trait HardwareProbe {
    fn probe(&self) -> HostFacts;
}

/// Probe this host once and return the cached facts.
pub fn probe_host() -> HostFacts {
    static FACTS: OnceLock<HostFacts> = OnceLock::new();
    FACTS.get_or_init(dispatch).clone()
}

#[cfg(windows)]
fn dispatch() -> HostFacts {
    super::probe_windows::probe()
}

#[cfg(target_os = "linux")]
fn dispatch() -> HostFacts {
    super::probe_linux::probe()
}

#[cfg(not(any(windows, target_os = "linux")))]
fn dispatch() -> HostFacts {
    super::probe_unsupported::probe()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_reports_at_least_one_logical_cpu() {
        let facts = probe_host();
        if std::env::var_os("SHEAF_PRINT_HOST_FACTS").is_some() {
            eprintln!("{facts:#?}");
        }
        assert!(facts.logical_cpus >= 1);
        assert!(!facts.platform.is_empty());
    }

    #[test]
    fn absent_devices_return_named_reasons() {
        let facts = probe_host();
        for capability in [&facts.hdd, &facts.rdma, &facts.cuda, &facts.io_uring] {
            if let Capability::Unsupported { reason } = capability {
                assert!(!reason.is_empty(), "an unsupported cause must be named");
            }
        }
    }
}
