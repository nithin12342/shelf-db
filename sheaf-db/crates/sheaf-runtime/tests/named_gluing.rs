// Timestamp: 2026-12-11_15-33-22 +05:30
// named_gluing.rs - architecture experiment D, local named-gluing gate.
// remote: origin https://github.com/nithin12342/shelf-db.git
// branch: combined-stack-feature-improvement
// top commit: dd3cc1623765e58f84b8a6c68885c2aab95d51ea
//
// This is a new file. It does not edit any existing file. The crate needs
// these two lines in consensus/mod.rs before this integration test builds:
//   pub mod named;
//   pub mod quorum;
//
// Every input comes from results/trilateral_same_env_2026-11-29_18-07-30
// /data_clean. No multi-host agreement result is fabricated.

use std::fs;
use std::path::{Path, PathBuf};

use sheaf_runtime::consensus::named::{
    agree_locally, nerve_is_connected, AgreementResult, BoundaryClaim, LocalPolicy, NamedShard,
};
use sheaf_runtime::consensus::quorum::{evaluate, intersect, IntersectionResult};

/// Data directory relative to the crate manifest.
const DATA_DIR: &str = "../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean";

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(DATA_DIR)
}

/// Read one repository data file as rows of trimmed string fields.
fn rows(name: &str) -> Vec<Vec<String>> {
    let path = data_dir().join(name);
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().split(',').map(|field| field.trim().to_owned()).collect())
        .collect()
}

/// Parse the integer part of a numeric field such as 6508.00.
fn number(row: &[String], index: usize) -> i64 {
    row[index]
        .split('.')
        .next()
        .expect("numeric field")
        .parse::<i64>()
        .expect("integer value")
}

/// Local nerve built only from the three repository tables.
struct LocalInput {
    shards: Vec<NamedShard>,
    claims: Vec<BoundaryClaim>,
    cells: Vec<String>,
}

fn local_input() -> LocalInput {
    let customers = rows("customer.csv");
    let orders = rows("orders.csv");
    let lineitems = rows("lineitem.csv");

    // Two customer identifiers come from the first two orders.csv rows.
    let customer_ids: Vec<i64> = orders.iter().take(2).map(|row| number(row, 1)).collect();
    // An order identifier that also appears in lineitem.csv comes from data.
    let first_order_id = number(&orders[0], 0);
    let shared_line = lineitems
        .iter()
        .find(|row| number(row, 1) == first_order_id)
        .expect("an orders.csv order also appears in lineitem.csv");
    let shared_order_id = number(shared_line, 1);

    let mut customer = NamedShard::local("customer");
    let mut order = NamedShard::local("orders");
    let mut line = NamedShard::local("lineitem");
    let mut cells = Vec::new();

    for id in &customer_ids {
        let cell = format!("customer_id:{id}");
        let customer_row = customers
            .iter()
            .find(|row| number(row, 0) == *id)
            .expect("customer.csv row");
        let value = number(customer_row, 0);
        customer.set(&cell, value);
        order.set(&cell, value);
        cells.push(cell);
    }

    let order_cell = format!("order_id:{shared_order_id}");
    order.set(&order_cell, shared_order_id);
    line.set(&order_cell, shared_order_id);
    cells.push(order_cell.clone());

    let shards = vec![customer, order, line];
    let mut claims = Vec::new();
    for shard in &shards {
        for cell in &cells {
            if let Some(value) = shard.sections.get(cell) {
                claims.push(BoundaryClaim::new(&shard.name, cell, *value));
            }
        }
    }
    LocalInput {
        shards,
        claims,
        cells,
    }
}

fn local_policy() -> LocalPolicy {
    LocalPolicy {
        max_rounds: 4,
        max_local_shards: 3,
        min_participants: 2,
    }
}

#[test]
fn local_agreement_on_a_connected_nerve() {
    let input = local_input();
    assert!(
        nerve_is_connected(&input.shards, &input.claims),
        "the three tables must form one connected nerve"
    );
    let result = agree_locally(&input.shards, &input.claims, local_policy());
    assert_eq!(
        result,
        AgreementResult::Agreed {
            rounds: 1,
            glued_cells: input.cells.len(),
        }
    );
}

#[test]
fn divergence_returns_explicit_no_agreement() {
    let mut input = local_input();
    assert!(nerve_is_connected(&input.shards, &input.claims));

    // The different value is a real customer identifier from customer.csv.
    let alternate = number(&rows("customer.csv")[1], 0);
    let target = input.cells[0].clone();
    let mut changed = 0usize;
    for claim in input.claims.iter_mut() {
        if claim.shard == "orders" && claim.cell == target {
            claim.value = alternate;
            changed += 1;
        }
    }
    assert_eq!(changed, 1, "one participant must change one claim");

    let result = agree_locally(&input.shards, &input.claims, local_policy());
    assert_eq!(
        result,
        AgreementResult::NoAgreement {
            residual: 1,
            rounds: local_policy().max_rounds,
        }
    );
}

#[test]
fn multi_shard_and_multi_host_cases_are_unsupported() {
    let mut too_many = local_input();
    let customers = rows("customer.csv");
    let segment_row = customers
        .iter()
        .find(|row| row[2] == "BUILDING")
        .expect("a market segment in customer.csv");
    let mut extra = NamedShard::local(format!("segment:{}", segment_row[2]));
    extra.set("segment:first", number(segment_row, 0));
    too_many.shards.push(extra);

    let result = agree_locally(&too_many.shards, &too_many.claims, local_policy());
    assert!(
        matches!(result, AgreementResult::Unsupported { .. }),
        "a case above the local shard limit must be Unsupported, got {result:?}"
    );

    let mut multi_host = local_input();
    multi_host.shards[2].host = "host-b".to_owned();
    let result = agree_locally(&multi_host.shards, &multi_host.claims, local_policy());
    match result {
        AgreementResult::Unsupported { reason } => {
            assert!(reason.contains("multi-host"), "reason must name the cause");
        }
        other => panic!("a multi-host case must be Unsupported, got {other:?}"),
    }
}

#[test]
fn quorum_reports_intersection_divergence_and_insufficiency() {
    let input = local_input();
    let cell = input.cells[0].clone();
    let cell_claims: Vec<BoundaryClaim> = input
        .claims
        .iter()
        .filter(|claim| claim.cell == cell)
        .cloned()
        .collect();

    let intersected = intersect(&cell, &cell_claims, 2);
    let expected_value = number(
        rows("customer.csv")
            .iter()
            .find(|row| number(row, 0) == number(&rows("orders.csv")[0], 1))
            .expect("customer.csv row"),
        0,
    );
    match intersected {
        IntersectionResult::Intersected {
            value,
            participants,
            ..
        } => {
            assert_eq!(value, expected_value);
            assert_eq!(participants.len(), 2);
        }
        other => panic!("two equal named claims must intersect, got {other:?}"),
    }

    let single = vec![cell_claims[0].clone()];
    match intersect(&cell, &single, 2) {
        IntersectionResult::Insufficient { have, need, .. } => {
            assert_eq!((have, need), (1, 2));
        }
        other => panic!("one participant cannot establish a quorum, got {other:?}"),
    }

    let alternate = number(&rows("customer.csv")[1], 0);
    let mut divergent = cell_claims.clone();
    divergent[1].value = alternate;
    match intersect(&cell, &divergent, 2) {
        IntersectionResult::Diverged {
            residual,
            distinct_values,
            ..
        } => {
            assert_eq!(residual, 1);
            assert_eq!(distinct_values, 2);
        }
        other => panic!("different exact values must diverge, got {other:?}"),
    }

    let report = evaluate(&input.claims, 2);
    assert_eq!(report.intersected, input.cells.len());
    assert_eq!(report.diverged, 0);
    assert_eq!(report.insufficient, 0);
    assert_eq!(report.residual, 0);
}
