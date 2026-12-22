// Timestamp: 2026-12-21_13-14-30 +05:30
// Distributed correctness tests over in-process primitives and frozen CSV fixtures.
//
// The module below is the production source compiled into this test crate with a path
// attribute. The parent session wires the same file into `sheaf-engine`'s checklist module.

#[path = "../../sheaf-engine/src/checklist/distributed_correctness.rs"]
mod distributed_correctness;

use std::path::Path;

use distributed_correctness::*;

const FIXTURE_DIR: &str = "../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean";

fn load_csv(name: &str) -> Vec<Vec<String>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE_DIR).join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.split(',').map(|cell| cell.trim().to_string()).collect())
        .collect()
}

fn parse_column(rows: &[Vec<String>], column: usize) -> f64 {
    rows.iter()
        .map(|row| row[column].parse::<f64>().expect("a numeric fixture cell"))
        .sum()
}

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1e-6 * right.abs().max(1.0)
}

#[test]
fn leader_lease_expiry_and_renew() {
    let mut lease = LeaderLease::new(1, 7, 10);
    assert!(lease.is_valid(9));
    assert!(!lease.is_valid(10));

    let expired = lease.renew(10, 5).unwrap_err();
    assert_eq!(expired, LeaseError::Expired { tick: 10, expiry: 10 });
    assert_eq!(expired.cause(), LEASE_EXPIRED);

    assert_eq!(lease.renew(5, 10).unwrap(), 15);
    assert_eq!(lease.check_owner(9, 6).unwrap_err(), LeaseError::NotOwner { expected: 7, actual: 9 });

    let stale = lease.acquire(8, 0, 6, 4).unwrap_err();
    assert_eq!(stale, LeaseError::StaleTerm { current: 1, proposed: 0 });
    lease.acquire(8, 2, 6, 4).unwrap();
    assert_eq!((lease.owner, lease.term, lease.expiry_tick), (8, 2, 10));
    assert!(lease.check_owner(8, 6).is_ok());
}

#[test]
fn quorum_config_requires_intersection() {
    let good = QuorumConfig::new(3, 2, 2).unwrap();
    assert!(good.intersects());

    assert_eq!(
        QuorumConfig::new(3, 1, 2).unwrap_err(),
        QuorumError::NoIntersection { read: 1, write: 2, replication_factor: 3 }
    );
    assert_eq!(QuorumConfig::new(0, 1, 1).unwrap_err(), QuorumError::EmptyReplication);
    assert_eq!(
        QuorumConfig::new(3, 4, 2).unwrap_err(),
        QuorumError::QuorumOutOfRange { quorum: 4, replication_factor: 3 }
    );
    assert_eq!(QuorumConfig::new(3, 0, 2).unwrap_err().cause(), "quorum out of range");
    assert_eq!(QuorumConfig::new(3, 1, 2).unwrap_err().cause(), "quorum sets do not intersect");
}

#[test]
fn hlc_stays_monotonic_under_synthetic_skew() {
    let mut clock = HybridLogicalClock::new(5);
    let mut previous = clock.now();
    // Physical time goes backwards and forwards. The logical clock must increase.
    for physical in [100u64, 90, 80, 95, 70, 120] {
        let stamp = clock.tick(physical);
        assert!(stamp > previous, "hlc must increase: {previous:?} then {stamp:?}");
        assert!(stamp.wall >= previous.wall);
        previous = stamp;
    }
    let remote = HlcTimestamp { wall: 200, counter: 4, node_id: 9 };
    let merged = clock.update(150, remote);
    assert!(merged > previous);
    assert_eq!(merged.wall, 200);
    assert_eq!(merged.counter, 5);
}

#[test]
fn lww_register_tie_breaks_on_node_id() {
    let mut register = LwwRegister::new();
    let base = HlcTimestamp { wall: 10, counter: 0, node_id: 1 };
    assert!(register.write("a", base));
    assert!(!register.write("b", base));
    assert!(register.write("c", HlcTimestamp { wall: 10, counter: 0, node_id: 2 }));
    assert!(!register.write("d", HlcTimestamp { wall: 10, counter: 0, node_id: 1 }));
    assert_eq!(register.read(), Some(&"c"));
    assert_eq!(register.timestamp(), Some(HlcTimestamp { wall: 10, counter: 0, node_id: 2 }));
    assert!(register.write("e", HlcTimestamp { wall: 11, counter: 0, node_id: 0 }));
    assert_eq!(register.read(), Some(&"e"));
}

#[test]
fn two_phase_commit_leaves_no_partial_write() {
    let mut txn = TwoPhaseCommit::new(&[1, 2]);
    txn.prepare(1, vec![("k1".to_string(), "v1".to_string())]).unwrap();
    txn.prepare(2, vec![("k2".to_string(), "v2".to_string())]).unwrap();
    txn.abort(2, "shard 2 rejected the write").unwrap();

    let error = txn.commit().unwrap_err();
    assert_eq!(error, TxnError::ParticipantAborted { shard: 2, cause: "shard 2 rejected the write" });
    assert_eq!(error.cause(), "transaction participant aborted");
    assert!(txn.read(1).is_empty());
    assert!(txn.read(2).is_empty());

    let mut missing = TwoPhaseCommit::new(&[1, 2]);
    missing.prepare(1, vec![("k1".to_string(), "v1".to_string())]).unwrap();
    assert_eq!(missing.commit().unwrap_err(), TxnError::NotPrepared { shard: 2 });
    assert!(missing.read(1).is_empty());

    let mut ok = TwoPhaseCommit::new(&[1, 2]);
    ok.prepare(1, vec![("k1".to_string(), "v1".to_string())]).unwrap();
    ok.prepare(2, vec![("k2".to_string(), "v2".to_string()), ("k3".to_string(), "v3".to_string())]).unwrap();
    assert_eq!(ok.commit().unwrap(), 3);
    assert_eq!(ok.read(1), &[("k1".to_string(), "v1".to_string())]);
    assert_eq!(ok.read(2).len(), 2);
}

#[test]
fn snapshot_read_excludes_later_writes() {
    let mut store = VersionedStore::new();
    store.write(1, &[("a".to_string(), "1".to_string()), ("b".to_string(), "1".to_string())]);
    store.write(2, &[("a".to_string(), "2".to_string())]);
    store.write(3, &[("c".to_string(), "3".to_string())]);

    let at_one = store.read_as_of(1);
    assert_eq!(at_one.get("a").map(String::as_str), Some("1"));
    assert_eq!(at_one.get("b").map(String::as_str), Some("1"));
    assert!(!at_one.contains_key("c"));

    let at_two = store.read_as_of(2);
    assert_eq!(at_two.get("a").map(String::as_str), Some("2"));
    assert_eq!(at_two.get("b").map(String::as_str), Some("1"));
    assert!(!at_two.contains_key("c"));

    assert_eq!(store.read_latest().len(), 3);
}

#[test]
fn consistent_hash_moves_only_the_new_node_range() {
    let mut before = ConsistentHash::new(128);
    for node in ["a", "b", "c"] {
        before.add_node(node);
    }
    let keys: Vec<String> = (0..1000).map(|index| format!("key-{index}")).collect();
    let owners: Vec<String> =
        keys.iter().map(|key| before.route_key(key).unwrap().to_string()).collect();

    let mut after = before.clone();
    after.add_node("d");
    let mut moved = 0usize;
    for (key, old_owner) in keys.iter().zip(&owners) {
        let new_owner = after.route_key(key).unwrap();
        if new_owner != old_owner {
            moved += 1;
            assert_eq!(new_owner, "d", "a moved key must go to the new node");
        }
    }
    let owned_by_new = keys.iter().filter(|key| after.route_key(key) == Some("d")).count();
    assert_eq!(moved, owned_by_new);
    assert!(after.nodes().contains("d"));
    assert!(moved > 0);
    assert!(moved * 2 < keys.len(), "the new node must not take most keys: {moved}");

    let mut repeat = ConsistentHash::new(128);
    for node in ["a", "b", "c", "d"] {
        repeat.add_node(node);
    }
    for key in &keys {
        assert_eq!(repeat.route_key(key), after.route_key(key));
    }
}

#[test]
fn merkle_detects_one_flipped_record() {
    let records: Vec<Vec<u8>> = (0..20).map(|index| format!("record-{index}").into_bytes()).collect();
    let left = MerkleTree::build(&records);
    let right = MerkleTree::build(&records);
    assert_eq!(left.root(), right.root());
    assert_eq!(left.diff(&right), Ok(()));

    let mut flipped = records.clone();
    flipped[13].push(b'!');
    let changed = MerkleTree::build(&flipped);
    let mismatch = left.diff(&changed).unwrap_err();
    assert_eq!(
        mismatch,
        MerkleMismatch::Leaf {
            index: 13,
            left: fnv1a(&records[13]),
            right: fnv1a(&flipped[13]),
        }
    );
    assert_eq!(mismatch.cause(), "merkle leaf mismatch");

    let short = MerkleTree::build(&records[..10]);
    assert_eq!(left.diff(&short).unwrap_err().cause(), "merkle tree shape mismatch");
}

#[test]
fn request_idempotency_replays_original_result() {
    let mut table = IdempotencyTable::new();
    assert_eq!(
        table.apply(42, "created".to_string()),
        ApplyOutcome::Applied { result: "created".to_string() }
    );
    assert_eq!(
        table.apply(42, "different".to_string()),
        ApplyOutcome::AlreadyApplied { result: "created".to_string() }
    );
    assert_eq!(table.result(42), Some("created"));
    assert_eq!(table.result(43), None);
}

#[test]
fn bounded_ring_applies_backpressure_without_drop() {
    let mut ring = BoundedRing::new(2);
    assert!(ring.push("one").is_ok());
    assert!(ring.push("two").is_ok());

    let (rejected, error) = ring.push("three").unwrap_err();
    assert_eq!(rejected, "three");
    assert_eq!(error, RingError::Full { capacity: 2 });
    assert_eq!(ring.len(), 2);

    assert_eq!(ring.pop(), Some("one"));
    assert!(ring.push("three").is_ok());
    assert_eq!(ring.pop(), Some("two"));
    assert_eq!(ring.pop(), Some("three"));
    assert!(ring.is_empty());
}

#[test]
fn csv_two_phase_aggregation_matches_central_execution() {
    let customer = load_csv("customer.csv");
    let orders = load_csv("orders.csv");
    assert!(!customer.is_empty());
    assert!(!orders.is_empty());

    let cases = [
        (&customer, AggregateSpec { column: 3, kind: AggregateKind::Sum }),
        (&customer, AggregateSpec { column: 0, kind: AggregateKind::Count }),
        (&orders, AggregateSpec { column: 3, kind: AggregateKind::Sum }),
        (&orders, AggregateSpec { column: 1, kind: AggregateKind::Sum }),
    ];
    for (rows, spec) in cases {
        let central = central_aggregate(rows, spec).unwrap();
        for shards in [1usize, 3, 7] {
            let distributed = distributed_aggregate(rows, shards, spec).unwrap();
            assert_eq!(distributed.count, central.count);
            assert!(close(distributed.sum, central.sum), "{distributed:?} against {central:?}");
        }
    }

    // Expected values come from the CSV, not from a constant.
    let expected_customer_value = parse_column(&customer, 3);
    let measured = distributed_aggregate(
        &customer,
        5,
        AggregateSpec { column: 3, kind: AggregateKind::Sum },
    )
    .unwrap();
    assert!(close(measured.sum, expected_customer_value));
    let expected_order_amount = parse_column(&orders, 3);
    let measured_orders =
        distributed_aggregate(&orders, 4, AggregateSpec { column: 3, kind: AggregateKind::Sum }).unwrap();
    assert!(close(measured_orders.sum, expected_order_amount));
}

#[test]
fn csv_pushdown_filter_matches_central_filter() {
    let customer = load_csv("customer.csv");
    let predicate = |row: &[String]| row[2] == "BUILDING";
    let spec = AggregateSpec { column: 3, kind: AggregateKind::Sum };

    let central_rows = pushdown_filter(&customer, predicate);
    let central = central_aggregate(&central_rows, spec).unwrap();

    let mut parts = Vec::new();
    for shard in &shard_rows(&customer, 4) {
        let filtered = pushdown_filter(shard, predicate);
        parts.push(partial_aggregate(&filtered, spec).unwrap());
    }
    let merged = merge_partials(&parts);

    assert_eq!(merged.count, central.count);
    assert!(close(merged.sum, central.sum));
    assert!(central.count > 0);

    let expected: f64 = customer
        .iter()
        .filter(|row| row[2] == "BUILDING")
        .map(|row| row[3].parse::<f64>().unwrap())
        .sum();
    assert!(close(merged.sum, expected));
}

#[test]
fn csv_aggregation_reports_named_errors() {
    let rows = vec![vec!["x".to_string(), "not-a-number".to_string()]];
    let bad = partial_aggregate(&rows, AggregateSpec { column: 1, kind: AggregateKind::Sum }).unwrap_err();
    assert_eq!(bad.cause(), "aggregate bad number");
    let missing = partial_aggregate(&rows, AggregateSpec { column: 5, kind: AggregateKind::Count }).unwrap_err();
    assert_eq!(missing.cause(), "aggregate missing column");
    let no_shards =
        distributed_aggregate(&rows, 0, AggregateSpec { column: 0, kind: AggregateKind::Count }).unwrap_err();
    assert_eq!(no_shards, AggregateError::NoShards);
}

#[test]
fn gossip_detects_dead_peer_with_named_cause() {
    let mut cluster = GossipCluster::new(&[1, 2, 3], 3);
    cluster.beat(1, 10).unwrap();
    cluster.beat(2, 10).unwrap();
    cluster.beat(3, 1).unwrap();

    // Before gossip, observer 2 has no knowledge of peer 1.
    let blind = cluster.detect(2, 12).unwrap();
    assert!(blind.contains(&FailureCause::DeadPeer { id: 1, last_heartbeat: 0, age: 12 }));

    cluster.gossip_round();
    cluster.gossip_round();
    let seen = cluster.detect(2, 12).unwrap();
    assert!(!seen.iter().any(|cause| matches!(cause, FailureCause::DeadPeer { id: 1, .. })));
    let dead = seen
        .iter()
        .find(|cause| matches!(cause, FailureCause::DeadPeer { id: 3, .. }))
        .expect("peer 3 is dead");
    assert_eq!(dead.cause(), "gossip dead peer");
    assert_eq!(dead, &FailureCause::DeadPeer { id: 3, last_heartbeat: 1, age: 11 });

    assert_eq!(cluster.beat(9, 1).unwrap_err(), FailureCause::UnknownPeer { id: 9 });
}
