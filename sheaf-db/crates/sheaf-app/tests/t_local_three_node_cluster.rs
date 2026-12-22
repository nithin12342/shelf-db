// Timestamp: 2026-12-22_11-15-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece
//
// Three node transport proof on real sockets and a real frozen CSV value.

use sheaf_runtime::consensus::{send_claims, BoundaryClaim, ProcessClaimServer};
use std::path::Path;

fn customer_count() -> i64 {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean/customer.csv");
    let text = std::fs::read_to_string(&path).expect("frozen customer CSV absent");
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .count() as i64
}

#[test]
fn three_nodes_exchange_real_csv_claims_over_tcp() {
    let value = customer_count();
    assert!(value > 0);

    let collector = ProcessClaimServer::bind("127.0.0.1:0").expect("bind collector");
    let address = collector.local_addr().expect("local address");

    let first = BoundaryClaim::new("shard-a", "customer-count", value);
    let second = BoundaryClaim::new("shard-b", "customer-count", value);
    let expected = vec![first.clone(), second.clone()];

    let sender_a = std::thread::spawn(move || send_claims(address, &[first]).expect("send shard a"));
    let sender_b = std::thread::spawn(move || send_claims(address, &[second]).expect("send shard b"));

    let mut received = Vec::new();
    received.push(collector.accept_claims(1).expect("accept shard a").remove(0));
    received.push(collector.accept_claims(1).expect("accept shard b").remove(0));
    sender_a.join().expect("join shard a");
    sender_b.join().expect("join shard b");

    received.sort_by(|a, b| a.shard.cmp(&b.shard));
    let mut sorted_expected = expected;
    sorted_expected.sort_by(|a, b| a.shard.cmp(&b.shard));
    assert_eq!(received, sorted_expected);
    assert!(received.iter().all(|claim| claim.value == value));

    println!("THREE_NODE_CLUSTER rows={value} claims={} sockets=tcp-loopback", received.len());
}
