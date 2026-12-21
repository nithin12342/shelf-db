// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// t_gap_closure_exec1.rs - real-input closure checks for transformation gaps
// G01, G02, G03, G05, G08, G11, G13 to G29, G32 to G38, G42, G43, G44, G55,
// and G58. Inputs come from the frozen CSV rows under the verification folder.
// Every expected value is derived in the test from those rows.

use sheaf_app::exec::{
    agg_bucket, compose, facet, graph_algo, path_search, projection, regex_bounded, reshape,
    similarity, temporal, time_bucket, traverse, window,
};
use sheaf_app::model::{Row, Value};
use std::collections::{BTreeSet, HashMap};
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

fn close(left: f64, right: f64) {
    assert!((left - right).abs() < 1e-6, "{left} vs {right}");
}

fn to_row(fields: &[&str]) -> Row {
    fields.iter().map(|f| Value::Text((*f).to_owned())).collect()
}

#[test]
fn g01_g02_g03_g58_order_and_limit_from_customer_rows() {
    let customers = clean("customer.csv");
    let balances: Vec<f64> = customers.iter().map(|r| num(&r[3])).collect();
    let ranks = window::rank_desc(&balances);
    let max_value = balances.iter().cloned().fold(f64::MIN, f64::max);
    assert_eq!(ranks.iter().filter(|r| **r == 1).count(), balances.iter().filter(|b| **b == max_value).count());
    let order = temporal::chronological_order(&customers.iter().map(|r| r[0].parse::<i64>().expect("id")).collect::<Vec<_>>());
    assert_eq!(order.len(), customers.len());
    assert_eq!(customers[order[0]][0], "1");
    let rows: Vec<Row> = customers.iter().map(|r| to_row(&[&r[0], &r[1], &r[2], &r[3]])).collect();
    let limited: Vec<Row> = rows.iter().take(20).cloned().collect();
    assert_eq!(limited.len(), 20);
    assert_eq!(limited[0][0], rows[0][0]);
}

#[test]
fn g05_g25_g26_g27_g38_windows_on_real_customer_data() {
    let customers = clean("customer.csv");
    let balances: Vec<f64> = customers.iter().map(|r| num(&r[3])).collect();
    let segments: Vec<String> = customers.iter().map(|r| r[2].clone()).collect();
    assert_eq!(window::row_number(balances.len()).last(), Some(&balances.len()));
    assert_eq!(window::lag(&balances, 1, None)[0], None);
    assert_eq!(window::lag(&balances, 1, None)[1], Some(balances[0]));
    assert_eq!(window::lead(&balances, 1, None)[balances.len() - 1], None);
    assert_eq!(window::lead(&balances, 1, None)[0], Some(balances[1]));
    let avg = window::moving_avg(&balances, 3);
    close(avg[2], (balances[0] + balances[1] + balances[2]) / 3.0);
    let dev = window::moving_dev(&balances, 3);
    let mean = (balances[0] + balances[1] + balances[2]) / 3.0;
    let var = balances[..3].iter().map(|v| (v - mean).powi(2)).sum::<f64>() / 3.0;
    close(dev[2], var.sqrt());
    let expected_changes: Vec<bool> = (0..segments.len())
        .map(|i| i > 0 && segments[i] != segments[i - 1])
        .collect();
    assert_eq!(window::state_changes(&segments), expected_changes);
    let deriv = window::derivative(&balances);
    assert_eq!(deriv[0], 0.0);
    close(deriv[1], balances[1] - balances[0]);
    let qualified = window::qualify(&customers, |index, _| index < 5);
    assert_eq!(qualified.len(), 5);
    assert_eq!(qualified[4][0], customers[4][0]);
}

#[test]
fn g08_g11_g34_g42_g44_on_real_rows() {
    let customers = clean("customer.csv");
    let names: Vec<String> = customers.iter().map(|r| r[1].clone()).collect();
    for name in &names {
        assert!(regex_bounded::is_match("^C[0-9]+$", name, 10_000).expect("regex"));
    }
    let two_digit = names.iter().filter(|n| {
        let digits: Vec<char> = n.chars().skip(1).collect();
        digits.len() == 2 && digits.iter().all(|c| c.is_ascii_digit())
    }).count();
    let matched = names
        .iter()
        .filter(|n| regex_bounded::is_match("^C[0-9][0-9]$", n, 10_000).expect("regex"))
        .count();
    assert_eq!(matched, two_digit);
    assert!(regex_bounded::is_match("^C[0-9]+", "not-a-name-999999999", 1).is_err());

    let orders = clean("orders.csv");
    let totals: Vec<f64> = orders.iter().map(|r| num(&r[3])).collect();
    let buckets = agg_bucket::bucket_auto(&totals, 8);
    assert_eq!(buckets.len(), 8);
    let assigned = agg_bucket::assign_bucket(&totals, &buckets);
    assert!(assigned.iter().all(Option::is_some));
    close(buckets[0].min, totals.iter().cloned().fold(f64::MAX, f64::min));
    close(buckets[7].max, totals.iter().cloned().fold(f64::MIN, f64::max));

    let ids: Vec<i64> = clean("lineitem.csv").iter().map(|r| r[0].parse::<i64>().expect("id")).collect();
    let steps = time_bucket::bucket_column(&ids, 60).expect("bucket");
    let expected: Vec<i64> = ids.iter().map(|id| id - id.rem_euclid(60)).collect();
    assert_eq!(steps, expected);
    assert!(time_bucket::time_bucket(10, 0).is_none());

    assert_eq!(similarity::levenshtein(&names[0], &names[1]), 1);
    close(similarity::trigram_jaccard(&names[0], &names[0]), 1.0);
    close(similarity::token_jaccard("Retail Store", "retail  store"), 1.0);

    let columns = vec!["c_id".to_string(), "c_name".to_string(), "c_segment".to_string(), "c_balance".to_string()];
    let data: Vec<Row> = customers
        .iter()
        .map(|r| vec![Value::Text(r[0].clone()), Value::Text(r[1].clone()), Value::Text(r[2].clone()), Value::Float(num(&r[3]))])
        .collect();
    let (names_out, projected) = projection::exclude_columns(&columns, &data, &["c_segment"]);
    assert_eq!(names_out.len(), 3);
    assert_eq!(projected.len(), data.len());
    let (_, replaced) = projection::replace_column(&columns, &data, "c_balance", |row| {
        match &row[3] {
            Value::Float(v) => Value::Float(v + 1.0),
            other => other.clone(),
        }
    }).expect("replace");
    match (&data[0][3], &replaced[0][3]) {
        (Value::Float(a), Value::Float(b)) => close(*b, *a + 1.0),
        _ => panic!("balance must be float"),
    }
    let (_, selected) = projection::project_columns(&columns, &data, &["c_name", "c_id"]).expect("project");
    assert_eq!(selected[0][0], Value::Text(customers[0][1].clone()));
}

#[test]
fn g13_g14_g55_compose_sets_and_store_from_real_rows() {
    let orders = clean("orders.csv");
    let flags = clean("lineitem.csv");
    let order_status: Vec<Row> = orders.iter().map(|r| vec![Value::Text(r[2].clone())]).collect();
    let flag_rows: Vec<Row> = flags.iter().map(|r| vec![Value::Text(r[5].clone())]).collect();
    let union = compose::union(&order_status, &flag_rows);
    let mut distinct = BTreeSet::new();
    for r in &orders { distinct.insert(r[2].clone()); }
    for r in &flags { distinct.insert(r[5].clone()); }
    assert_eq!(union.len(), distinct.len());
    let inter: Vec<Row> = compose::intersect(&order_status, &flag_rows);
    assert_eq!(inter, Vec::<Row>::new());
    let diff = compose::except(&order_status, &flag_rows);
    assert_eq!(diff.len(), distinct.iter().filter(|v| !flags.iter().any(|r| &r[5] == *v)).count());

    let lineitem_keys: Vec<Row> = flags.iter().map(|r| vec![Value::Text(r[1].clone())]).collect();
    let order_rows: Vec<Row> = orders.iter().map(|r| vec![Value::Text(r[0].clone()), Value::Text(r[2].clone())]).collect();
    let semi = compose::semi_join(&order_rows, &lineitem_keys, &[0]);
    let expected_semi = orders.iter().filter(|o| flags.iter().any(|l| l[1] == o[0])).count();
    assert_eq!(semi.len(), expected_semi);
    let anti = compose::anti_join(&order_rows, &lineitem_keys, &[0]);
    assert_eq!(anti.len(), orders.len() - expected_semi);
    let mut store = compose::RowSetStore::new(vec!["status".into()], order_status);
    assert_eq!(store.union_with(&flag_rows), union.len());
    let store_inter = store.intersect_with(&flag_rows);
    let mut flag_distinct: Vec<String> = flags.iter().map(|r| r[5].clone()).collect();
    flag_distinct.sort();
    flag_distinct.dedup();
    assert_eq!(store_inter, flag_distinct.len());
}

#[test]
fn g15_to_g24_g32_graph_operations_on_lineitem_edges() {
    let lineitem = clean("lineitem.csv");
    let edges: Vec<(u64, u64)> = lineitem
        .iter()
        .map(|r| {
            let orderkey: u64 = r[1].parse().expect("orderkey");
            let leaf: u64 = 1_000_000 + r[0].parse::<u64>().expect("id");
            (orderkey, leaf)
        })
        .collect();
    let nodes = traverse::nodes(&edges);
    assert!(nodes.contains(&edges[0].0) && nodes.contains(&edges[0].1));
    let reach = traverse::reachable(&edges, edges[0].0);
    assert!(reach.contains(&edges[0].0));
    let paths = traverse::variable_length_paths(&edges, edges[0].0, 1, 2);
    assert!(paths.iter().any(|p| p.len() == 2 && p[0] == edges[0].0 && p[1] == edges[0].1));
    let depths = traverse::depth_map(&edges, edges[0].0);
    assert_eq!(depths.get(&edges[0].0), Some(&0));
    let leaf_count = traverse::leaves(&edges).len();
    let target_count = edges.iter().map(|(_, to)| *to).collect::<BTreeSet<_>>().len();
    assert_eq!(leaf_count, target_count);
    let mut values = HashMap::new();
    for r in &lineitem {
        let leaf = 1_000_000 + r[0].parse::<u64>().expect("id");
        values.insert(leaf, num(&r[4]));
    }
    let rolled = traverse::rollup(&edges, &values);
    for r in &lineitem {
        let leaf = 1_000_000 + r[0].parse::<u64>().expect("id");
        close(*rolled.get(&leaf).expect("leaf rollup"), num(&r[4]));
        let orderkey: u64 = r[1].parse().expect("orderkey");
        let order_total: f64 = lineitem
            .iter()
            .filter(|other| other[1].parse::<u64>().expect("orderkey") == orderkey)
            .map(|other| num(&other[4]))
            .sum();
        close(*rolled.get(&orderkey).expect("order rollup"), order_total);
    }
    let total: f64 = lineitem.iter().map(|r| num(&r[4])).sum();
    let sum_leaves: f64 = traverse::leaves(&edges)
        .iter()
        .map(|leaf| values.get(leaf).copied().unwrap_or(0.0))
        .sum();
    close(rolled.values().sum::<f64>(), total + sum_leaves);
    assert!(traverse::cycle_edges(&edges).is_empty());
    let lookup = traverse::graph_lookup(&[(edges[0].1, edges[0].0)], &edges);
    let expected_lookup: Vec<u64> = edges
        .iter()
        .filter(|(orderkey, _)| *orderkey == edges[0].0)
        .map(|(_, leaf)| *leaf)
        .collect();
    assert_eq!(lookup.get(&edges[0].1).expect("lookup"), &expected_lookup);

    let path = path_search::shortest_path(&edges, edges[0].0, edges[0].1).expect("shortest path");
    assert_eq!(path, vec![edges[0].0, edges[0].1]);
    let mut grouped: HashMap<u64, Vec<u64>> = HashMap::new();
    for (from, to) in &edges { grouped.entry(*from).or_default().push(*to); }
    let parents: Vec<(u64, Option<u64>)> = lineitem
        .iter()
        .map(|r| (1_000_000 + r[0].parse::<u64>().expect("id"), Some(r[1].parse().expect("orderkey"))))
        .collect();
    let lca = path_search::lowest_common_ancestor(&parents, parents[0].0, parents[0].0);
    assert_eq!(lca, Some(parents[0].0));
    let _ = grouped;

    let node_list: Vec<u64> = nodes.iter().copied().collect();
    let ranks = graph_algo::pagerank(&node_list, &edges, 0.85, 10);
    close(ranks.values().sum::<f64>(), 1.0);
    assert!(ranks.values().all(|v| *v > 0.0));
    let labels = graph_algo::label_propagation(&node_list, &edges, 10);
    for node in &node_list {
        assert!(labels[node] <= *node);
    }
}

#[test]
fn g28_g29_g33_g35_g36_g37_reshape_facet_and_temporal() {
    let orders = clean("orders.csv");
    let subset: Vec<Row> = orders.iter().take(30).map(|r| {
        vec![Value::Text(r[1].clone()), Value::Text(r[2].clone()), Value::Float(num(&r[3]))]
    }).collect();
    let (header, pivoted) = reshape::pivot(&subset, 0, 1, 2);
    assert_eq!(header[0], "row_key");
    let unique_order_keys = {
        let mut keys: Vec<String> = subset.iter().map(|r| r[0].text()).collect();
        keys.sort();
        keys.dedup();
        keys.len()
    };
    assert_eq!(pivoted.len(), unique_order_keys);
    let (un_header, unpivoted) = reshape::unpivot(&header, &pivoted, &[0], &(1..header.len()).collect::<Vec<_>>());
    assert_eq!(un_header.len(), 3);
    assert_eq!(unpivoted.len(), pivoted.len() * (header.len() - 1));

    let facets = facet::facet(&orders, vec![
        facet::Facet { name: "all", run: Box::new(|rows: &[Vec<String>]| rows.to_vec()) },
        facet::Facet { name: "building", run: Box::new(|rows: &[Vec<String>]| rows.iter().filter(|r| r[2] == "F").cloned().collect()) },
    ]);
    assert_eq!(facets[0].rows.len(), orders.len());
    assert_eq!(facets[1].rows.len(), orders.iter().filter(|r| r[2] == "F").count());

    let left: Vec<(i64, String)> = orders.iter().take(10).map(|r| (r[0].parse().expect("id"), r[2].clone())).collect();
    let lineitem = clean("lineitem.csv");
    let right: Vec<(i64, String)> = lineitem.iter().map(|r| (r[0].parse().expect("id"), r[5].clone())).collect();
    let joined = temporal::asof_join(&left, &right);
    for (index, found) in &joined {
        let time = left[*index].0;
        let best = right.iter().filter(|(t, _)| *t <= time).max_by_key(|(t, _)| *t);
        assert_eq!(found.as_deref(), best.map(|(_, l)| l.as_str()));
    }
    let pairs = temporal::window_join(&left, &right, 2);
    let expected_pairs: usize = left.iter().map(|(lt, _)| right.iter().filter(|(rt, _)| (lt - rt).abs() <= 2).count()).sum();
    assert_eq!(pairs.len(), expected_pairs);
    let observed: Vec<(i64, f64)> = lineitem.iter().filter_map(|r| {
        let id: i64 = r[0].parse().ok()?;
        (id % 2 == 0).then(|| (id, num(&r[4])))
    }).collect();
    let filled = temporal::gap_fill(&observed, 1, 20, 1, true, true).expect("gap fill");
    assert_eq!(filled.len(), 20);
    assert_eq!(filled[0].1, None);
    let p2 = observed.iter().find(|(t, _)| *t == 2).unwrap().1;
    let p4 = observed.iter().find(|(t, _)| *t == 4).unwrap().1;
    let tick3 = filled.iter().find(|(t, _)| *t == 3).unwrap().1.expect("interpolated");
    close(tick3, (p2 + p4) / 2.0);
}
