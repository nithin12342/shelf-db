// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_gap_closure_exec2.rs - real-input closure checks for transformation gaps
// G07, G30, G31, G39 to G41, G45 to G55, and G56. Inputs come from the frozen
// CSV rows. Every expected value is derived from those rows.

use sheaf_app::exec::{
    collection_ops, continuous, mutation, partition_clause, sequence, sketch, text_search,
    version_query,
};
use sheaf_app::model::{Row, Value};
use sheaf_storage::bcsf::{
    collection::{CollectionState, StoredCollection},
    doc_type::{self, DocValue},
    sketch_state::SketchState,
    text_index::TextIndexState,
};
use sheaf_storage::lsp::{
    partition_spec::PartitionSpec,
    ttl::TtlPolicy,
    version::VersionStore,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rows(path: &Path) -> Vec<Vec<String>> {
    std::fs::read_to_string(path)
        .expect("read csv fixture")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|f| f.trim().to_owned()).collect())
        .collect()
}

fn clean(name: &str) -> Vec<Vec<String>> {
    rows(&root().join("results/trilateral_same_env_2026-11-29_18-07-30/data_clean").join(name))
}

fn fixture(name: &str) -> Vec<Vec<String>> {
    rows(&root().join("results/verification_2026-12-21_08-48-39/data").join(name))
}

fn num(text: &str) -> f64 {
    text.parse().expect("numeric csv field")
}

fn customer_rows() -> Vec<Row> {
    clean("customer.csv")
        .iter()
        .map(|r| vec![
            Value::Int(r[0].parse().expect("id")),
            Value::Text(r[1].clone()),
            Value::Text(r[2].clone()),
            Value::Float(num(&r[3])),
        ])
        .collect()
}

#[test]
fn g07_g39_g40_sketch_operations_and_persisted_state() {
    let customers = clean("customer.csv");
    let names: Vec<Vec<u8>> = customers.iter().map(|r| r[1].as_bytes().to_vec()).collect();
    let distinct = customers.iter().map(|r| r[1].clone()).collect::<BTreeSet<_>>().len();
    let mut hll = sketch::HyperLogLog::new(12).expect("hll");
    for name in &names {
        hll.add(name);
    }
    let estimate = hll.estimate();
    assert!((estimate as i64 - distinct as i64).abs() <= 10, "HLL {estimate} vs {distinct}");
    let persisted = SketchState::HyperLogLog(hll.registers().to_vec()).persist();
    let restored = SketchState::load(&persisted).expect("load hll");
    assert_eq!(restored, SketchState::HyperLogLog(hll.registers().to_vec()));
    let mut corrupted = persisted.clone();
    let last = corrupted.len() - 1;
    corrupted[last] ^= 0xff;
    assert!(SketchState::load(&corrupted).is_err());

    let ids: Vec<u64> = customers.iter().map(|r| r[0].parse().expect("id")).collect();
    let even: Vec<u64> = ids.iter().copied().filter(|id| id % 2 == 0).collect();
    let odd: Vec<u64> = ids.iter().copied().filter(|id| id % 2 == 1).collect();
    assert_eq!(sketch::bitmap_intersect_count(&[even.clone(), odd.clone()]), 0);
    assert_eq!(sketch::bitmap_intersect_count(&[even.clone(), even.clone()]), even.len());
    let bitmap = SketchState::Bitmap(even.clone()).persist();
    assert_eq!(SketchState::load(&bitmap).expect("bitmap"), SketchState::Bitmap(even));

    let mut bloom = sketch::BloomFilter::new(2048, 4).expect("bloom");
    for name in &names { bloom.insert(name); }
    for name in &names { assert!(bloom.might_contain(name)); }
    let bloom_state = SketchState::Bloom { bits: bloom.bits().to_vec(), hashes: 4 };
    assert_eq!(SketchState::load(&bloom_state.persist()).expect("bloom"), bloom_state);

    let orders = clean("orders.csv");
    let mut cms = sketch::CountMinSketch::new(128, 4).expect("cms");
    let mut true_counts: BTreeMap<String, u64> = BTreeMap::new();
    for r in &orders {
        cms.add(r[2].as_bytes(), 1);
        *true_counts.entry(r[2].clone()).or_insert(0) += 1;
    }
    for (status, count) in &true_counts {
        assert!(cms.estimate(status.as_bytes()) >= *count);
    }
    let cms_state = SketchState::CountMin { width: 128, depth: 4, counters: cms.counters().to_vec() };
    assert_eq!(SketchState::load(&cms_state.persist()).expect("cms"), cms_state);

    let mut cuckoo = sketch::CuckooFilter::new(256, 2).expect("cuckoo");
    for name in names.iter().take(100) { cuckoo.insert(name).expect("cuckoo insert"); }
    for name in names.iter().take(100) { assert!(cuckoo.contains(name)); }
}

#[test]
fn g41_text_search_rank_and_index_persistence() {
    let merchants = fixture("payment_merchants.csv");
    let categories: Vec<&str> = merchants.iter().map(|r| r[1].as_str()).collect();
    let index = text_search::TextIndex::build(&categories);
    assert_eq!(index.document_count(), merchants.len());
    let ranked = index.rank("retail", 1.2, 0.75);
    let expected_first = merchants.iter().position(|r| r[1] == "retail").expect("retail category");
    assert_eq!(ranked[0].0, expected_first);
    let snippet = text_search::snippet(&merchants[0][1], &merchants[0][1][..3], 12);
    assert!(!snippet.is_empty());
    let tokens: Vec<Vec<String>> = categories.iter().map(|c| text_search::tokenize(c)).collect();
    let state = TextIndexState::from_tokens(&tokens);
    let persisted = state.persist();
    assert_eq!(TextIndexState::load(&persisted).expect("text index"), state);
    let mut corrupted = persisted;
    let last = corrupted.len() - 1;
    corrupted[last] ^= 0xff;
    assert!(TextIndexState::load(&corrupted).is_err());
}

#[test]
fn g43_sequence_matcher_on_lineitem_return_flags() {
    let lineitem = clean("lineitem.csv");
    let events: Vec<(&str, f64)> = lineitem
        .iter()
        .map(|r| (r[5].as_str(), num(&r[4])))
        .collect();
    let r_positions = events.iter().filter(|(label, _)| *label == "R").count();
    let a_positions = events.iter().filter(|(label, _)| *label == "A").count();
    assert_eq!(sequence::match_sequence(&events, &[sequence::Step::label("R")]).len(), r_positions);
    assert_eq!(sequence::match_sequence(&events, &[sequence::Step::label("A")]).len(), a_positions);
    let pattern = [sequence::Step::label("A"), sequence::Step::label("R")];
    let expected = events.windows(2).filter(|w| w[0].0 == "A" && w[1].0 == "R").count();
    assert_eq!(sequence::match_sequence(&events, &pattern).len(), expected);
}

#[test]
fn g30_g31_documents_arrays_and_json_extract() {
    let accounts = fixture("payment_accounts.csv");
    let object = DocValue::Object(vec![
        ("id".into(), DocValue::Int(accounts[0][0].parse().expect("id"))),
        ("owner".into(), DocValue::Text(accounts[0][1].clone())),
        ("tags".into(), DocValue::Array(vec![
            DocValue::Text(accounts[0][2].clone()),
            DocValue::Text("active".into()),
        ])),
    ]);
    let mut bytes = Vec::new();
    object.encode(&mut bytes);
    let (decoded, consumed) = DocValue::decode(&bytes).expect("decode doc");
    assert_eq!(consumed, bytes.len());
    assert_eq!(decoded, object);
    assert_eq!(doc_type::json_extract(&decoded, "tags.0"), Some(DocValue::Text(accounts[0][2].clone())));
    let tags = doc_type::json_extract(&decoded, "tags").expect("tags");
    assert_eq!(doc_type::unnest(&tags).len(), 2);
    let updated = doc_type::json_set(&decoded, "owner", DocValue::Text("changed".into())).expect("set");
    assert_eq!(doc_type::json_extract(&updated, "owner"), Some(DocValue::Text("changed".into())));
}

#[test]
fn g45_g46_g47_g49_mutations_on_customer_rows() {
    let customers = clean("customer.csv");
    let data = customer_rows();
    let columns = vec!["c_id".into(), "c_name".into(), "c_segment".into(), "c_balance".into()];
    let building = customers.iter().filter(|r| r[2] == "BUILDING").count();
    let updated = mutation::update_rows(&columns, &data, "c_balance", |row| {
        row[2] == Value::Text("BUILDING".into())
    }, |row| match &row[3] {
        Value::Float(v) => Value::Float(v + 10.0),
        other => other.clone(),
    }).expect("update");
    assert_eq!(updated.affected, building);
    let first_updated = updated.rows.iter().position(|r| r[2] == Value::Text("BUILDING".into())).unwrap();
    match (&data[first_updated][3], &updated.rows[first_updated][3]) {
        (Value::Float(a), Value::Float(b)) => assert!((*b - *a - 10.0).abs() < 1e-9),
        _ => panic!("balance must be float"),
    }
    let negative = customers.iter().filter(|r| num(&r[3]) < 0.0).count();
    let deleted = mutation::delete_rows(&data, |row| matches!(&row[3], Value::Float(v) if *v < 0.0));
    assert_eq!(deleted.affected, negative);
    assert_eq!(deleted.rows.len(), data.len() - negative);
    let incoming = vec![vec![Value::Int(1), Value::Text("UPDATED".into()), Value::Text("X".into()), Value::Float(1.0)]];
    let merged = mutation::merge_rows(&columns, &data, &incoming, "c_id").expect("merge");
    assert_eq!(merged.affected, 1);
    assert_eq!(merged.rows.len(), data.len());
    assert_eq!(merged.rows[0][1], Value::Text("UPDATED".into()));
    let mut labels: Vec<Vec<String>> = vec![Vec::new(); data.len()];
    mutation::set_label(&data, &mut labels, 0, "active").expect("set label");
    mutation::set_label(&data, &mut labels, 0, "active").expect("idempotent label");
    assert_eq!(labels[0], vec!["active"]);
    assert!(mutation::remove_label(&data, &mut labels, 0, "active").expect("remove"));
    assert!(labels[0].is_empty());
}

#[test]
fn g48_g54_collections_sorted_sets_and_persistence() {
    let customers = clean("customer.csv");
    let mut sets = collection_ops::SortedSet::default();
    let members: Vec<(String, f64)> = customers.iter().map(|r| (r[1].clone(), num(&r[3]))).collect();
    let borrowed: Vec<(&str, f64)> = members.iter().map(|(n, s)| (n.as_str(), *s)).collect();
    assert_eq!(sets.zadd(&borrowed), customers.len());
    assert_eq!(sets.score(&customers[0][1]), Some(num(&customers[0][3])));
    let negatives = customers.iter().filter(|r| num(&r[3]) < 0.0).count();
    let mut copy = sets.clone();
    assert_eq!(copy.zremrangebyscore(f64::MIN, -1e-9), negatives);
    let union = collection_ops::zunionstore(&[&sets, &sets]);
    assert_eq!(union.scores.len(), sets.scores.len());

    let mut store = collection_ops::CollectionStore::new();
    store.create("customer", collection_ops::Collection::Hash(BTreeMap::new()));
    store.create("events", collection_ops::Collection::List(Vec::new()));
    store.create("stream", collection_ops::Collection::Stream(Vec::new()));
    assert_eq!(store.hset("customer", "C1", "BUILDING").expect("hset"), 1);
    assert_eq!(store.hset("customer", "C1", "BUILDING").expect("hset"), 0);
    assert_eq!(store.lpush("events", "first").expect("lpush"), 1);
    assert_eq!(store.xadd("stream", "event").expect("xadd"), 1);
    assert_eq!(store.xadd("stream", "event2").expect("xadd"), 2);

    let mut state = CollectionState::default();
    state.collections.insert("customer".into(), StoredCollection::Hash(
        customers.iter().map(|r| (r[1].clone(), r[2].clone())).collect(),
    ));
    state.sorted_sets.insert("balances".into(), sets.scores.clone());
    let encoded = state.encode();
    assert_eq!(CollectionState::decode(&encoded).expect("collection decode"), state);
    assert!(CollectionState::decode(&encoded[..encoded.len() - 1]).is_err());
}

#[test]
fn g50_g51_g52_partition_ttl_and_versions() {
    let customers = clean("customer.csv");
    let segments: Vec<String> = customers.iter().map(|r| r[2].clone()).collect();
    let bounds = vec!["AUTOMOBILE".to_string(), "MACHINERY".to_string()];
    let range = PartitionSpec::Range { bounds: bounds.clone() };
    let routed = partition_clause::route_rows(&range, &segments).expect("route range");
    for (index, segment) in segments.iter().enumerate() {
        let expected = if *segment <= bounds[0] { 0 } else if *segment <= bounds[1] { 1 } else { 2 };
        assert!(routed[expected].contains(&index));
    }
    assert_eq!(routed.iter().map(Vec::len).sum::<usize>(), customers.len());
    let hash = PartitionSpec::Hash { partitions: 4 };
    let hash_routed = partition_clause::route_rows(&hash, &segments).expect("route hash");
    assert_eq!(hash_routed.iter().map(Vec::len).sum::<usize>(), customers.len());
    let orders = clean("orders.csv");
    let order_ids: Vec<String> = orders.iter().map(|r| r[0].clone()).collect();
    let time = PartitionSpec::Time { step: 100, origin: 0, partitions: 4 };
    for (index, key) in order_ids.iter().enumerate() {
        let assignment = partition_clause::assign(&time, key).expect("assign time");
        let id: i64 = key.parse().expect("id");
        assert_eq!(assignment.partition, id.div_euclid(100).rem_euclid(4) as usize);
        assert_eq!(time.route(key).unwrap(), assignment.partition);
        let _ = index;
    }
    for spec in [&range, &hash, &time] {
        assert_eq!(&PartitionSpec::decode(&spec.encode()).expect("spec decode"), spec);
    }

    let lineitem = clean("lineitem.csv");
    let expiry_rows: Vec<Vec<i64>> = lineitem.iter().map(|r| vec![r[0].parse().expect("id")]).collect();
    let policy = TtlPolicy { expiry_column: 0, expire_at: 400 };
    let sweep = policy.sweep(&expiry_rows);
    let expected_retained = lineitem.iter().filter(|r| r[0].parse::<i64>().unwrap() > 400).count();
    assert_eq!(sweep.retained.len(), expected_retained);
    assert_eq!(sweep.expired.len(), lineitem.len() - expected_retained);

    let mut store = VersionStore::new();
    for customer in &customers {
        let balance: f64 = num(&customer[3]);
        store.put(&customer[0], 1, &customer[3]).expect("put v1");
        store.put(&customer[0], 2, &format!("{}", balance + 1.0)).expect("put v2");
    }
    assert_eq!(version_query::as_of(&store, &customers[0][0], 1), Some(customers[0][3].clone()));
    let snapshot = version_query::as_of_snapshot(&store, 2);
    assert_eq!(snapshot.len(), customers.len());
    let first = snapshot.iter().find(|(k, _)| k == &customers[0][0]).unwrap();
    assert_eq!(first.1, format!("{}", num(&customers[0][3]) + 1.0));
    assert!(store.put(&customers[0][0], 2, "dup").is_err());
    let versions: Vec<u64> = vec![1, 5, 2, 8, 3];
    assert_eq!(version_query::filter_versions(&versions, 4), vec![0, 2, 4]);
}

#[test]
fn g53_continuous_rollup_and_g56_g57_host_gates() {
    let lineitem = clean("lineitem.csv");
    let rows: Vec<(i64, f64)> = lineitem.iter().map(|r| (r[0].parse().expect("id"), num(&r[4]))).collect();
    let mut rollup = continuous::ContinuousRollup::new(100).expect("rollup");
    assert_eq!(rollup.refresh(&rows), lineitem.len());
    assert_eq!(rollup.refresh(&rows), 0);
    let total_sum: f64 = rows.iter().map(|(_, v)| *v).sum();
    let rolled_sum: f64 = rollup.buckets.values().map(|b| b.sum).sum();
    assert!((rolled_sum - total_sum).abs() < 1e-6);
    let rolled_count: u64 = rollup.buckets.values().map(|b| b.count).sum();
    assert_eq!(rolled_count as usize, lineitem.len());

    let locked = sheaf_engine::sharding::distributed_lock::acquire_distributed_lock(
        "customer:1",
        "worker-a",
    ).expect("lock call");
    assert!(matches!(
        locked,
        sheaf_engine::sharding::distributed_lock::DistributedLock::Unsupported { .. }
    ));
    let error = sheaf_engine::sharding::distributed_lock::acquire_distributed_lock("", "w")
        .expect_err("empty name must error");
    assert!(error.contains("lock name"), "{error}");
}
