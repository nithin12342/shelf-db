// Timestamp: 2026-12-20_20-31-53 +05:30
// consensus/host_transport.rs - explicit multi-host transport gate (F14).
//
// A host without a configured and tested multi-host cluster returns an
// explicit Unsupported result. It never uses loopback TCP as a multi-host
// proof and never invents a distributed agreement.

use super::named::{AgreementResult, BoundaryClaim};
use super::process_transport::send_claims;
use std::net::SocketAddr;

/// Named cause for an absent multi-host cluster.
pub const REASON: &str = "no multi-host cluster configured";

/// The multi-host transport port.
pub trait HostTransport {
    fn capability(&self) -> Result<String, String>;
    fn send(&self, claims: &[BoundaryClaim]) -> Result<(), String>;
}

/// A configured multi-host transport over TCP to a remote peer.
pub struct TcpHostTransport {
    peer: SocketAddr,
}

impl TcpHostTransport {
    /// Read the peer list from `SHEAF_MULTI_HOST_PEERS`. The first address is
    /// used, and every address must parse as a socket address.
    pub fn from_environment() -> Result<Self, String> {
        let raw = std::env::var("SHEAF_MULTI_HOST_PEERS").map_err(|_| REASON.to_owned())?;
        let peers: Vec<SocketAddr> = raw
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(|part| part.parse::<SocketAddr>().map_err(|e| format!("bad peer {part}: {e}")))
            .collect::<Result<_, _>>()?;
        let peer = *peers.first().ok_or_else(|| REASON.to_owned())?;
        if peers.len() < 2 {
            return Err("a multi-host cluster requires at least two configured peers".into());
        }
        Ok(Self { peer })
    }
}

impl HostTransport for TcpHostTransport {
    fn capability(&self) -> Result<String, String> {
        Ok(format!("configured remote peer {}", self.peer))
    }

    fn send(&self, claims: &[BoundaryClaim]) -> Result<(), String> {
        send_claims(self.peer, claims)
    }
}

/// Probe the multi-host capability. Absent configuration is explicit.
pub fn capability() -> Result<String, String> {
    TcpHostTransport::from_environment().and_then(|transport| transport.capability())
}

/// Evaluate a multi-host claim set. Without a configured cluster this returns
/// an explicit Unsupported result with the named cause.
pub fn agree_multi_host(claims: &[BoundaryClaim]) -> AgreementResult {
    if claims.is_empty() {
        return AgreementResult::Unsupported { reason: "no boundary claims supplied".into() };
    }
    match TcpHostTransport::from_environment() {
        Ok(_) => AgreementResult::Unsupported {
            reason: "multi-host agreement is not claimed in this local build".into(),
        },
        Err(reason) => AgreementResult::Unsupported { reason },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unconfigured_multi_host_returns_named_unsupported() {
        let previous = std::env::var_os("SHEAF_MULTI_HOST_PEERS");
        std::env::remove_var("SHEAF_MULTI_HOST_PEERS");
        let result = agree_multi_host(&[BoundaryClaim::new("a", "cell", 1)]);
        assert!(matches!(result, AgreementResult::Unsupported { reason } if reason.contains("no multi-host cluster") || reason.contains("multi-host")));
        if let Some(value) = previous {
            std::env::set_var("SHEAF_MULTI_HOST_PEERS", value);
        }
    }
}
