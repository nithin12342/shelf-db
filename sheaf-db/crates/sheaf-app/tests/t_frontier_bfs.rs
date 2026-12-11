// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// t_frontier_bfs - integration tests for architecture experiment A.
// The module files are included by path because mod.rs stays unchanged.
// The native backend is linked Zig code, so the parity test below calls the
// real C ABI on real rows from the trilateral data set.

#![allow(dead_code)]

#[path = "../src/exec/frontier.rs"]
mod frontier;
#[path = "../src/exec/incidence_csr.rs"]
mod incidence_csr;
#[path = "../src/exec/sieve.rs"]
mod sieve;
#[path = "../src/exec/frontier_algorithm.rs"]
mod frontier_algorithm;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use frontier::Frontier;
use frontier_algorithm::{
    anti_semi_join, frontier_bfs, native_backend_available, native_pullback_sieve_words,
    native_zig_abi_version, Backend, ExpansionResult, Unsupported, MAX_UNIVERSE, ZIG_ABI_VERSION,
    ZIG_OK,
};
use incidence_csr::IncidenceCsr;
use sieve::Sieve;

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("results")
        .join("trilateral_same_env_2026-11-29_18-07-30")
        .join("data_clean")
}

fn read_rows(file: &str) -> Vec<Vec<String>> {
    let path = data_dir().join(file);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {}", path.display(), error));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|field| field.trim().to_string()).collect())
        .collect()
}

fn parse_id(field: &str, row: usize, file: &str) -> u64 {
    field.parse::<u64>().unwrap_or_else(|error| {
        panic!("bad id {} in {} row {}: {}", field, file, row, error)
    })
}

struct Model {
    vertex_count: usize,
    word_count: usize,
    edges: Vec<(usize, usize)>,
    adjacency: BTreeMap<usize, BTreeSet<usize>>,
    customer_rows: Vec<Vec<String>>,
    order_rows: Vec<Vec<String>>,
    lineitem_rows: Vec<Vec<String>>,
    order_vertex: BTreeMap<u64, usize>,
}

fn build_model() -> Model {
    let customer_rows = read_rows("customer.csv");
    let order_rows = read_rows("orders.csv");
    let lineitem_rows = read_rows("lineitem.csv");

    let customers = customer_rows.len();
    let orders = order_rows.len();
    let lineitems = lineitem_rows.len();
    let vertex_count = customers + orders + lineitems;

    let mut customer_vertex = BTreeMap::new();
    for (index, row) in customer_rows.iter().enumerate() {
        let id = parse_id(&row[0], index, "customer.csv");
        customer_vertex.insert(id, index);
    }
    let mut order_vertex = BTreeMap::new();
    for (index, row) in order_rows.iter().enumerate() {
        let id = parse_id(&row[0], index, "orders.csv");
        order_vertex.insert(id, customers + index);
    }

    let mut edges = Vec::new();
    for (index, row) in order_rows.iter().enumerate() {
        let order_id = parse_id(&row[0], index, "orders.csv");
        let customer_id = parse_id(&row[1], index, "orders.csv");
        edges.push((order_vertex[&order_id], customer_vertex[&customer_id]));
    }
    for (index, row) in lineitem_rows.iter().enumerate() {
        let order_key = parse_id(&row[1], index, "lineitem.csv");
        edges.push((customers + orders + index, order_vertex[&order_key]));
    }

    let mut adjacency: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for &(from, to) in &edges {
        adjacency.entry(from).or_default().insert(to);
    }

    Model {
        vertex_count,
        word_count: vertex_count / 64 + usize::from(vertex_count % 64 != 0),
        edges,
        adjacency,
        customer_rows,
        order_rows,
        lineitem_rows,
        order_vertex,
    }
}

fn to_frontier(vertex_count: usize, set: &BTreeSet<usize>) -> Frontier {
    let mut frontier = Frontier::new(vertex_count);
    for &vertex in set {
        frontier.insert(vertex);
    }
    frontier
}

fn lineitem_vertices(model: &Model) -> BTreeSet<usize> {
    let start = model.customer_rows.len() + model.order_rows.len();
    (start..model.vertex_count).collect()
}

fn excluded_orders(model: &Model) -> BTreeSet<usize> {
    model
        .order_vertex
        .iter()
        .filter(|(id, _)| **id % 2 == 1)
        .map(|(_, vertex)| *vertex)
        .collect()
}

fn independent_layer(
    adjacency: &BTreeMap<usize, BTreeSet<usize>>,
    allowed: &BTreeSet<usize>,
    frontier: &BTreeSet<usize>,
    visited: &BTreeSet<usize>,
) -> (BTreeSet<usize>, u64) {
    let mut next = BTreeSet::new();
    let mut touches = 0u64;
    for &vertex in frontier {
        if let Some(neighbors) = adjacency.get(&vertex) {
            for &neighbor in neighbors {
                touches += 1;
                if allowed.contains(&neighbor) && !visited.contains(&neighbor) {
                    next.insert(neighbor);
                }
            }
        }
    }
    (next, touches)
}

fn independent_bfs(
    adjacency: &BTreeMap<usize, BTreeSet<usize>>,
    allowed: &BTreeSet<usize>,
    seeds: &BTreeSet<usize>,
    max_depth: usize,
    word_count: usize,
) -> (BTreeSet<usize>, usize, u64, u64) {
    let mut visited: BTreeSet<usize> = seeds.intersection(allowed).copied().collect();
    let mut current = visited.clone();
    let mut depth = 0usize;
    let mut touches = 0u64;
    while depth < max_depth && !current.is_empty() {
        let (next, layer_touches) = independent_layer(adjacency, allowed, &current, &visited);
        touches += layer_touches;
        depth += 1;
        if next.is_empty() {
            break;
        }
        visited.extend(next.iter().copied());
        current = next;
    }
    let word_ops = 2u64 * word_count as u64 * depth as u64;
    (current, depth, word_ops, touches)
}

#[test]
fn frontier_bfs_matches_independent_walk() {
    let model = build_model();
    assert!(model.customer_rows.len() > 0);
    assert!(model.order_rows.len() > 0);
    assert!(model.lineitem_rows.len() > 0);

    let incidence = IncidenceCsr::from_edges(model.vertex_count, &model.edges);
    for vertex in 0..model.vertex_count {
        let produced: BTreeSet<usize> = incidence.neighbors(vertex).iter().copied().collect();
        let expected = model.adjacency.get(&vertex).cloned().unwrap_or_default();
        assert_eq!(produced, expected, "adjacency differs at vertex {}", vertex);
    }

    let excluded = excluded_orders(&model);
    let sieve = Sieve::from_excluded(model.vertex_count, &to_frontier(model.vertex_count, &excluded));
    let seeds_set = lineitem_vertices(&model);
    let seeds = to_frontier(model.vertex_count, &seeds_set);
    let max_depth = model.vertex_count;
    let allowed: BTreeSet<usize> = (0..model.vertex_count)
        .filter(|vertex| !excluded.contains(vertex))
        .collect();
    let (want_frontier, want_depth, want_word_ops, want_touches) =
        independent_bfs(&model.adjacency, &allowed, &seeds_set, max_depth, model.word_count);

    let got: ExpansionResult = frontier_bfs(
        &incidence,
        &sieve,
        &seeds,
        max_depth,
        Backend::Prototype,
    )
    .expect("prototype backend must run with real rows");

    assert_eq!(got.depth, want_depth);
    assert_eq!(got.frontier, to_frontier(model.vertex_count, &want_frontier));
    assert_eq!(got.incidence_touches, want_touches);
    assert_eq!(got.word_ops, want_word_ops);
    assert!(want_depth > 1, "the walk must traverse more than one layer");
    assert!(!want_frontier.is_empty(), "the walk must admit vertices");
}

#[test]
fn anti_semi_join_matches_independent_layer() {
    let model = build_model();
    let incidence = IncidenceCsr::from_edges(model.vertex_count, &model.edges);
    let sieve = Sieve::all(model.vertex_count);
    let taken = model.lineitem_rows.len() / 10;
    let line_start = model.customer_rows.len() + model.order_rows.len();
    let frontier_set: BTreeSet<usize> = (line_start..line_start + taken).collect();
    let visited_set: BTreeSet<usize> = model
        .order_vertex
        .iter()
        .filter(|(id, _)| **id <= taken as u64)
        .map(|(_, vertex)| *vertex)
        .collect();
    let allowed = (0..model.vertex_count).collect::<BTreeSet<usize>>();
    let (want, want_touches) =
        independent_layer(&model.adjacency, &allowed, &frontier_set, &visited_set);

    let got = anti_semi_join(
        &incidence,
        &sieve,
        &to_frontier(model.vertex_count, &frontier_set),
        &to_frontier(model.vertex_count, &visited_set),
        Backend::Prototype,
    )
    .expect("prototype backend must run with real rows");

    assert_eq!(got.frontier, to_frontier(model.vertex_count, &want));
    assert_eq!(got.depth, 1);
    assert_eq!(got.incidence_touches, want_touches);
    assert_eq!(got.word_ops, 2u64 * model.word_count as u64);
    for vertex in got.frontier.set_bits() {
        assert!(!visited_set.contains(&vertex));
    }

    let all_orders: BTreeSet<usize> = model.order_vertex.values().copied().collect();
    let blocked = anti_semi_join(
        &incidence,
        &sieve,
        &to_frontier(model.vertex_count, &frontier_set),
        &to_frontier(model.vertex_count, &all_orders),
        Backend::Prototype,
    )
    .expect("prototype backend must run with real rows");
    assert!(blocked.frontier.is_empty());
}

#[test]
fn depth_limit_error_names_data_derived_limit() {
    let model = build_model();
    let incidence = IncidenceCsr::from_edges(model.vertex_count, &model.edges);
    let sieve = Sieve::all(model.vertex_count);
    let seeds = to_frontier(model.vertex_count, &lineitem_vertices(&model));
    let requested = model.vertex_count + 1;

    let got = frontier_bfs(
        &incidence,
        &sieve,
        &seeds,
        requested,
        Backend::Prototype,
    )
    .unwrap_err();

    assert_eq!(
        got,
        Unsupported::DepthLimitExceeded {
            limit: model.vertex_count,
            requested,
        }
    );
}

#[test]
fn native_zig_kernel_is_active_on_real_rows() {
    let model = build_model();
    assert!(model.customer_rows.len() > 0);
    assert!(model.order_rows.len() > 0);
    assert!(model.lineitem_rows.len() > 0);

    let incidence = IncidenceCsr::from_edges(model.vertex_count, &model.edges);
    let excluded = excluded_orders(&model);
    let excluded_frontier = to_frontier(model.vertex_count, &excluded);
    let sieve = Sieve::from_excluded(model.vertex_count, &excluded_frontier);
    let seeds_set = lineitem_vertices(&model);
    let seeds = to_frontier(model.vertex_count, &seeds_set);
    let max_depth = model.vertex_count;

    // The version comes from the linked Zig archive through live FFI.
    assert_eq!(native_zig_abi_version(), ZIG_ABI_VERSION);
    assert!(native_zig_abi_version() > 0);
    native_backend_available().expect("the linked native backend must be available");

    let allowed: BTreeSet<usize> = (0..model.vertex_count)
        .filter(|vertex| !excluded.contains(vertex))
        .collect();
    let visited_layer: BTreeSet<usize> =
        seeds_set.intersection(&allowed).copied().collect();
    let (want_frontier, want_depth, want_word_ops, want_touches) =
        independent_bfs(&model.adjacency, &allowed, &seeds_set, max_depth, model.word_count);

    let native = frontier_bfs(&incidence, &sieve, &seeds, max_depth, Backend::NativeZig)
        .expect("native Zig backend must run with real rows");
    assert_eq!(native.frontier, to_frontier(model.vertex_count, &want_frontier));
    assert_eq!(native.depth, want_depth);
    assert_eq!(native.word_ops, want_word_ops);
    assert_eq!(native.incidence_touches, want_touches);
    assert!(want_depth > 1, "the walk must traverse more than one layer");
    assert!(!want_frontier.is_empty(), "the walk must admit vertices");

    let prototype = frontier_bfs(&incidence, &sieve, &seeds, max_depth, Backend::Prototype)
        .expect("prototype backend must run with real rows");
    assert_eq!(native, prototype, "native and reference backends must agree");

    // One native layer must match the independent layer on real rows.
    let taken = model.lineitem_rows.len() / 10;
    let line_start = model.customer_rows.len() + model.order_rows.len();
    let frontier_set: BTreeSet<usize> = (line_start..line_start + taken).collect();
    let all_orders: BTreeSet<usize> = model.order_vertex.values().copied().collect();
    let (want_layer, want_layer_touches) =
        independent_layer(&model.adjacency, &allowed, &frontier_set, &visited_layer);
    let layer = anti_semi_join(
        &incidence,
        &sieve,
        &to_frontier(model.vertex_count, &frontier_set),
        &to_frontier(model.vertex_count, &visited_layer),
        Backend::NativeZig,
    )
    .expect("native Zig layer must run with real rows");
    assert_eq!(layer.frontier, to_frontier(model.vertex_count, &want_layer));
    assert_eq!(layer.depth, 1);
    assert_eq!(layer.word_ops, 2u64 * model.word_count as u64);
    assert_eq!(layer.incidence_touches, want_layer_touches);
    let blocked = anti_semi_join(
        &incidence,
        &sieve,
        &to_frontier(model.vertex_count, &frontier_set),
        &to_frontier(model.vertex_count, &all_orders),
        Backend::NativeZig,
    )
    .expect("native Zig layer must run with real rows");
    assert!(blocked.frontier.is_empty());

    // The second Zig kernel computes the real sieve through live FFI.
    let mut produced = vec![0u64; model.word_count];
    let status =
        native_pullback_sieve_words(excluded_frontier.words(), &mut produced, model.vertex_count);
    assert_eq!(status, ZIG_OK);
    assert_eq!(produced.as_slice(), sieve.as_frontier().words());

    assert_eq!(Backend::NativeZig.as_str(), "native-zig");
    assert_eq!(Backend::Prototype.as_str(), "prototype");
}

#[test]
fn operation_counters_stay_within_derived_bounds() {
    let model = build_model();
    let incidence = IncidenceCsr::from_edges(model.vertex_count, &model.edges);
    let sieve = Sieve::all(model.vertex_count);
    let seeds = to_frontier(model.vertex_count, &lineitem_vertices(&model));

    let got = frontier_bfs(
        &incidence,
        &sieve,
        &seeds,
        model.vertex_count,
        Backend::Prototype,
    )
    .expect("prototype backend must run with real rows");

    let word_bound = 2u64 * model.word_count as u64 * model.vertex_count as u64;
    assert!(got.word_ops <= word_bound);
    assert_eq!(got.word_ops, 2u64 * model.word_count as u64 * got.depth as u64);
    let neighbor_entries: u64 = model.adjacency.values().map(|set| set.len() as u64).sum();
    assert!(got.incidence_touches <= neighbor_entries * got.depth as u64);
    assert!(got.incidence_touches > 0);
}

#[test]
fn universe_limit_error_names_data_universe() {
    let too_large = MAX_UNIVERSE + 1;
    let incidence = IncidenceCsr::from_edges(too_large, &[]);
    let sieve = Sieve::all(too_large);
    let seeds = Frontier::new(too_large);

    let got = frontier_bfs(&incidence, &sieve, &seeds, 0, Backend::Prototype).unwrap_err();
    assert_eq!(
        got,
        Unsupported::UniverseTooLarge {
            vertices: too_large,
            max: MAX_UNIVERSE,
        }
    );
}
