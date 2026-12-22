// Timestamp: 2026-12-22_12-17-34 +05:30

use serde_json::{json, Value};
use sheaf_engine::checklist::distributed_correctness::*;
use std::path::Path;

fn customer_rows() -> Result<Vec<Vec<String>>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean/customer.csv");
    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    Ok(text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|cell| cell.trim().to_owned()).collect())
        .collect())
}

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1e-6 * right.abs().max(1.0)
}

/// Run the distributed correctness primitives on real CSV data.
pub fn run() -> Result<Value, String> {
    let quorum = QuorumConfig::new(3, 2, 2).map_err(|error| error.cause().to_owned())?;

    let mut clock = HybridLogicalClock::new(5);
    let mut previous = clock.now();
    let mut monotonic = true;
    for physical in [100u64, 90, 80, 95, 70, 120] {
        let stamp = clock.tick(physical);
        monotonic &= stamp > previous;
        previous = stamp;
    }

    let mut register = LwwRegister::new();
    register.write("a", HlcTimestamp { wall: 10, counter: 0, node_id: 1 });
    let tie = register.write("c", HlcTimestamp { wall: 10, counter: 0, node_id: 2 });
    let winner = register.read().copied().unwrap_or("").to_owned();

    let mut txn = TwoPhaseCommit::new(&[1, 2]);
    txn.prepare(1, vec![("k1".into(), "v1".into())]).map_err(|error| error.cause().to_owned())?;
    txn.prepare(2, vec![("k2".into(), "v2".into())]).map_err(|error| error.cause().to_owned())?;
    txn.abort(2, "shard 2 rejected the write").map_err(|error| error.cause().to_owned())?;
    let aborted = txn.commit().is_err() && txn.read(1).is_empty() && txn.read(2).is_empty();

    let mut hash = ConsistentHash::new(128);
    for node in ["a", "b", "c"] {
        hash.add_node(node);
    }
    let keys: Vec<String> = (0..1000).map(|index| format!("key-{index}")).collect();
    let before: Vec<Option<String>> = keys
        .iter()
        .map(|key| hash.route_key(key).map(str::to_owned))
        .collect();
    hash.add_node("d");
    let moved = keys
        .iter()
        .zip(&before)
        .filter(|(key, old)| hash.route_key(key).map(str::to_owned) != **old)
        .count();

    let mut idempotency = IdempotencyTable::new();
    idempotency.apply(42, "created".to_owned());
    let replay = matches!(
        idempotency.apply(42, "different".to_owned()),
        ApplyOutcome::AlreadyApplied { .. }
    );

    let mut ring = BoundedRing::new(2);
    ring.push("one").map_err(|error| format!("{:?}", error.1))?;
    ring.push("two").map_err(|error| format!("{:?}", error.1))?;
    let backpressure = ring.push("three").is_err() && ring.len() == 2;

    let rows = customer_rows()?;
    let spec = AggregateSpec { column: 3, kind: AggregateKind::Sum };
    let central = central_aggregate(&rows, spec).map_err(|error| error.cause().to_owned())?;
    let distributed = distributed_aggregate(&rows, 5, spec).map_err(|error| error.cause().to_owned())?;
    let aggregate_ok = close(central.sum, distributed.sum) && central.count == distributed.count;

    let mut cluster = GossipCluster::new(&[1, 2, 3], 3);
    cluster.beat(1, 10).map_err(|error| error.cause().to_owned())?;
    cluster.beat(2, 10).map_err(|error| error.cause().to_owned())?;
    cluster.beat(3, 1).map_err(|error| error.cause().to_owned())?;
    cluster.gossip_round();
    cluster.gossip_round();
    let dead = cluster
        .detect(2, 12)
        .map_err(|error| error.cause().to_owned())?
        .iter()
        .any(|cause| matches!(cause, FailureCause::DeadPeer { id: 3, .. }));

    Ok(json!({
        "quorum_intersects": quorum.intersects(),
        "hlc_monotonic": monotonic,
        "lww_tie_accepted": tie,
        "lww_winner": winner,
        "two_phase_abort_has_no_partial_write": aborted,
        "consistent_hash_moved_keys": moved,
        "idempotent_replay": replay,
        "backpressure_without_drop": backpressure,
        "aggregate_rows": central.count,
        "aggregate_sum": central.sum,
        "aggregate_matches": aggregate_ok,
        "gossip_dead_peer": dead
    }))
}
