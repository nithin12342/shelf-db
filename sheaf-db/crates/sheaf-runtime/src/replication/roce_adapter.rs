// Timestamp: 2026-12-20_20-31-53 +05:30
// replication/roce_adapter.rs - RoCEv2 over Ethernet capability adapter (F03).

use super::port::{Ack, Capability, RdmaTransport, ReplicationError, Result};
use super::SectionDelta;
#[cfg(target_os = "linux")]
use std::path::Path;

/// Named cause for an absent RDMA device.
pub const NO_DEVICE: &str = "no RDMA device";

fn device_present() -> Option<String> {
    if let Ok(device) = std::env::var("SHEAF_RDMA_DEVICE") {
        if !device.trim().is_empty() {
            return Some(device);
        }
    }
    #[cfg(target_os = "linux")]
    {
        if Path::new("/sys/class/infiniband").read_dir().ok().and_then(|mut d| d.next()).is_some() {
            return Some("infiniband device".into());
        }
    }
    let system_root = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"));
    for dll in ["ibverbs.dll", "libibverbs.dll", "mlx5.dll"] {
        if system_root.join("System32").join(dll).exists() {
            return Some(dll.into());
        }
    }
    None
}

/// RoCEv2 adapter. It reports the real device state and never posts a fake
/// write when no RDMA device exists.
#[derive(Clone, Debug, Default)]
pub struct RoceAdapter;

impl RoceAdapter {
    pub fn new() -> Self {
        Self
    }

    /// The link layer is Ethernet for RoCEv2. Absent hardware is explicit.
    pub fn link_layer(&self) -> Capability {
        match device_present() {
            Some(_device) => Capability::Available,
            None => Capability::Unsupported { reason: NO_DEVICE.into() },
        }
    }

    /// Detail text for a present device, or the named cause.
    pub fn link_detail(&self) -> String {
        match device_present() {
            Some(device) => format!("RoCEv2 over Ethernet using {device}"),
            None => NO_DEVICE.into(),
        }
    }
}

impl RdmaTransport for RoceAdapter {
    fn capability(&self) -> Capability {
        self.link_layer()
    }

    fn post_write(&self, _delta: &SectionDelta) -> Result<Ack> {
        match self.link_layer() {
            Capability::Available { .. } => Err(ReplicationError::Unsupported(
                "RoCEv2 post_write requires a native verbs endpoint and is not linked on this build".into(),
            )),
            Capability::Unsupported { reason } => Err(ReplicationError::Unsupported(reason)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_device_is_reported_and_never_acknowledged() {
        let adapter = RoceAdapter::new();
        if let Capability::Unsupported { reason } = adapter.capability() {
            assert!(reason.contains("RDMA"));
            let error = adapter.post_write(&SectionDelta::new(1, 2, vec![1])).expect_err("no ack");
            assert!(matches!(error, ReplicationError::Unsupported(_)));
        }
    }
}
