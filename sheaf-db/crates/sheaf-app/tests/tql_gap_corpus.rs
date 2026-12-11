// Timestamp: 2026-12-06_15-34-06 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Top commit: 364e4c6d60fd4543cf812e350aa7fe9e03e56f13
//
// Validate the TQL gap corpus against the active engine.
//
// Each case is a standalone program with DEFINE statements and one MATCH.
// The test calls the production `topological::execute_bulk` path. The path
// lexes, parses, validates, loads the local complex, and runs the query.
// A case with no INSERT statements scans zero cells, so a successful call
// proves that the active frontend and executor accept the text.

use sheaf_app::topological::execute_bulk;

const CORPUS: &str = include_str!("../../../tests/corpus/tql_gap_corpus.tql");

#[test]
fn every_case_is_accepted_by_the_active_executor() {
    let mut cases = 0usize;
    let mut identifiers = Vec::new();

    for chunk in CORPUS.split("\n-- CASE ").skip(1) {
        let (identifier, program) = chunk
            .split_once('\n')
            .expect("a case must hold an identifier line and a program");
        let identifier = identifier.trim();
        assert!(!identifier.is_empty(), "a case identifier must not be empty");

        let outcome = execute_bulk(program);
        assert!(
            outcome.is_ok(),
            "case {identifier} was rejected by the active executor: {:?}",
            outcome.err()
        );

        identifiers.push(identifier.to_string());
        cases += 1;
    }

    assert_eq!(cases, 48, "the corpus must hold 48 cases");
    assert_eq!(identifiers.len(), identifiers.iter().collect::<std::collections::HashSet<_>>().len(),
        "case identifiers must be unique");
}

#[test]
fn the_corpus_holds_no_removed_row_form_or_forbidden_clause() {
    // Source SQL text sits in comment lines. Check only the executable lines.
    let code = CORPUS
        .lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .collect::<Vec<_>>()
        .join("\n")
        .to_ascii_uppercase();
    let lowered = code;
    assert!(!lowered.contains("MATCH ROWS"), "the corpus must not use MATCH ROWS");
    assert!(!lowered.contains("COUNT(*)"), "the corpus must not use COUNT(*)");
    assert!(!lowered.contains("ORDER BY"), "the corpus must not use ORDER BY");
    assert!(!lowered.contains("LIMIT "), "the corpus must not use LIMIT");
    assert!(!lowered.contains(" DISTINCT "), "the corpus must not use DISTINCT");
    assert!(!lowered.contains(" LIKE "), "the corpus must not use LIKE");
}
