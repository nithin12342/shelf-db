// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/replication.rs - real TCP delta replication and RDMA capability gate
// (F03, F11, F31, MF-12).
//
// Deltas travel over the loopback TCP adapter between a sender and a receiver.
// Loopback TCP is a local transport and is never reported as RDMA. The RDMA
// capability is probed separately through the RoCE adapter.

use sheaf_runtime::replication::roce_adapter::RoceAdapter;
use sheaf_runtime::replication::{
    tcp_adapter, Capability as TransportCapability, RdmaTransport, ReplicationTransport,
    SectionDelta, SectionState, TcpReceiver, TcpSender,
};

/// Result of one TCP delta exchange between a sender and a receiver endpoint.
#[derive(Clone, Debug)]
pub struct TransportOutcome {
    pub acknowledged: Vec<u64>,
    pub received: Vec<SectionDelta>,
    pub sender_state: SectionState,
    pub receiver_state: SectionState,
}

/// Report of one replication run plus the separate RDMA capability state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplicationReport {
    pub sent: usize,
    pub acknowledged: Vec<u64>,
    pub applied_deltas: usize,
    pub sections: usize,
    pub fingerprint: String,
    pub matched_baseline: bool,
    pub rdma: TransportCapability,
    pub rdma_detail: String,
}

fn fingerprint_hex(state: &SectionState) -> String {
    state.fingerprint().to_hex().to_string()
}

/// Send deltas over a real loopback TCP socket and receive them on the other
/// endpoint. The receiver binds an ephemeral port, the sender connects to it.
pub fn exchange_over_local_tcp(
    deltas: &[SectionDelta],
) -> Result<TransportOutcome, String> {
    if deltas.is_empty() {
        return Err("no deltas to replicate".into());
    }
    let mut receiver = TcpReceiver::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let addr = receiver.local_addr().map_err(|e| e.to_string())?;
    let count = deltas.len();
    let handle = std::thread::spawn(move || -> Result<(Vec<SectionDelta>, SectionState), String> {
        tcp_adapter::accept(&mut receiver).map_err(|e| e.to_string())?;
        let mut state = SectionState::default();
        let mut received = Vec::with_capacity(count);
        for _ in 0..count {
            let delta = receiver.receive().map_err(|e| e.to_string())?;
            state.apply(&delta);
            received.push(delta);
        }
        Ok((received, state))
    });
    let sender = TcpSender::connect(addr).map_err(|e| e.to_string())?;
    let mut acknowledged = Vec::with_capacity(count);
    for delta in deltas {
        let ack = sender.send(delta).map_err(|e| e.to_string())?;
        acknowledged.push(ack.sequence);
    }
    let (received, receiver_state) = handle
        .join()
        .map_err(|_| "receiver thread panicked".to_string())??;
    let expected_acks: Vec<u64> = deltas.iter().map(|delta| delta.sequence).collect();
    if acknowledged != expected_acks {
        return Err(format!(
            "acknowledgement sequences {acknowledged:?} do not match sent sequences {expected_acks:?}"
        ));
    }
    if received != deltas {
        return Err("received deltas do not equal the sent deltas".into());
    }
    let mut sender_state = SectionState::default();
    sender_state.apply_all(deltas);
    Ok(TransportOutcome { acknowledged, received, sender_state, receiver_state })
}

/// Replicate a batch of section deltas between two TCP endpoints and prove
/// that both merged states have the same fingerprint. The RDMA capability is
/// reported separately and is never satisfied by the TCP path.
pub fn replicate_deltas(deltas: &[SectionDelta]) -> Result<ReplicationReport, String> {
    if deltas.is_empty() {
        return Err("no deltas to replicate".into());
    }
    let outcome = exchange_over_local_tcp(deltas)?;
    let sender_fp = fingerprint_hex(&outcome.sender_state);
    let receiver_fp = fingerprint_hex(&outcome.receiver_state);
    let matched_baseline = sender_fp == receiver_fp;
    if !matched_baseline {
        return Err(format!(
            "replicated state fingerprint {receiver_fp} does not match baseline {sender_fp}"
        ));
    }
    let rdma_adapter = RoceAdapter::new();
    let rdma = rdma_adapter.capability();
    let rdma_detail = rdma_adapter.link_detail();
    Ok(ReplicationReport {
        sent: deltas.len(),
        acknowledged: outcome.acknowledged,
        applied_deltas: outcome.receiver_state.applied_count(),
        sections: outcome.receiver_state.section_count(),
        fingerprint: receiver_fp,
        matched_baseline,
        rdma,
        rdma_detail,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deltas_round_trip_over_loopback_tcp_with_identical_state() {
        let deltas = vec![
            SectionDelta::new(1, 10, vec![0x0f, 0x00]),
            SectionDelta::new(2, 10, vec![0x33, 0x00]),
            SectionDelta::new(3, 11, vec![0xaa]),
        ];
        let report = replicate_deltas(&deltas).expect("replication");
        assert_eq!(report.sent, 3);
        assert_eq!(report.applied_deltas, 3);
        assert_eq!(report.sections, 2);
        assert!(report.matched_baseline);
    }
}
