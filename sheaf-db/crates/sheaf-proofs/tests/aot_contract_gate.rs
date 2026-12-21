// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// aot_contract_gate.rs - check the generated AOT rule table against the Lean
// output (F31). Every expected value comes from the emitted header, the
// emitted manifest, or the Lean rule table source. No expected value is a
// literal in this file.

use sheaf_proofs::generated;
use sheaf_proofs::{GeneratedRules, HandwrittenRules, RuleOracle};
use std::path::PathBuf;

/// The Lean rule table source is the source of truth for the emitted table.
const RULE_TABLE: &str = include_str!("../../../proofs/RuleTable.lean");

fn emitted() -> generated::EmittedTable {
    generated::parse_header(generated::HEADER).expect("parse emitted header")
}

/// Extract every `<id> <name> <theorem>` entry from proofs/RuleTable.lean.
fn table_entries() -> Vec<String> {
    let body = RULE_TABLE
        .split_once("def entries")
        .expect("RuleTable.lean holds def entries")
        .1
        .split_once("def digest")
        .expect("RuleTable.lean holds def digest")
        .0;
    let mut entries = Vec::new();
    for segment in body.split('(').skip(1) {
        let Some(tuple) = segment.split(')').next() else { continue };
        let parts: Vec<&str> = tuple.split(',').map(str::trim).collect();
        if parts.len() != 3 {
            continue;
        }
        let Some(id) = parts[0].parse::<u16>().ok() else { continue };
        let name = parts[1].trim_matches('"');
        let theorem = parts[2].trim_matches('"');
        if name.is_empty() || theorem.is_empty() {
            continue;
        }
        entries.push(format!("{id} {name} {theorem}"));
    }
    entries
}

#[test]
fn the_generated_header_matches_the_lean_rule_table() {
    let table = emitted();
    let entries = table_entries();
    assert!(!entries.is_empty(), "Lean rule table has no entries");
    assert_eq!(entries.len(), table.rules.len(), "Lean rule count drift");
    for (entry, rule) in entries.iter().zip(table.rules.iter()) {
        assert_eq!(*entry, format!("{} {} {}", rule.id, rule.name, rule.theorem));
    }
}

#[test]
fn the_generated_manifest_matches_the_lean_table() {
    let entries = table_entries();
    let manifest: Vec<&str> =
        generated::MANIFEST.lines().filter(|line| !line.is_empty()).collect();
    assert_eq!(manifest, entries);
}

#[test]
fn the_generated_digest_matches_the_lean_table_sum() {
    let entries = table_entries();
    let sum: u64 = entries
        .iter()
        .map(|entry| {
            let mut parts = entry.splitn(3, ' ');
            let id: u64 = parts.next().expect("id").parse().expect("numeric id");
            let name = parts.next().expect("name");
            let theorem = parts.next().expect("theorem");
            id + name.len() as u64 + theorem.len() as u64
        })
        .sum();
    assert_eq!(sum, emitted().digest);
    assert_eq!(sum, GeneratedRules::load().expect("load").digest());
}

#[test]
fn the_production_oracle_proves_each_lean_theorem_name() {
    let oracle = GeneratedRules::load().expect("load");
    for rule in oracle.table().rules.iter() {
        assert!(oracle.is_verified(rule.id), "rule {} is not verified", rule.id);
        assert!(
            RULE_TABLE.contains(rule.theorem.as_str()),
            "theorem {} is absent from RuleTable.lean",
            rule.theorem
        );
    }
}

#[test]
fn the_production_oracle_rejects_an_unproved_rule() {
    let oracle = GeneratedRules::load().expect("load");
    let next = oracle.table().rules.iter().map(|rule| rule.id).max().unwrap_or(0) + 1;
    assert!(!oracle.is_verified(next));
    assert_eq!(oracle.source(), "lean-emitted-header");
    assert_eq!(oracle.fallback_reason(), None);
}

#[test]
fn the_handwritten_fallback_reports_its_source() {
    let hand = HandwrittenRules;
    assert_eq!(hand.source(), "handwritten-mirror");
    assert!(hand.fallback_reason().is_some());
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/RuleTable.lean");
    assert!(path.exists(), "Lean rule table must exist");
}
