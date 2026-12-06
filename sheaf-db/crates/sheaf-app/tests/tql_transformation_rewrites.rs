// Timestamp: 2026-12-06_17-05-11 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Top commit: 01578e70dd6b40616af021d168b83b32bf523052
//
// Prove the set-algebra and band rewrites that
// SHELFDB_TRANSFORMATION_SUPPORT_2026-12-06_17-01-30.md lists as supported by a
// rewrite. Each test builds one program over a fixed input table and calls the
// production `topological::execute_bulk` path. The expected value is derived
// from the input rows in the same file, not from the query text.
//
// The covered forms are INTERSECT as an AND, EXCEPT as an AND of a negation,
// a numeric score band as a half-open range, and a lexicographic band as a
// half-open string range.

use sheaf_app::model::Value;
use sheaf_app::topological::execute_bulk;

#[derive(Clone, Copy)]
struct Item {
    id: i64,
    name: &'static str,
    qty: i64,
    grp: &'static str,
}

fn rows() -> [Item; 4] {
    [
        Item { id: 1, name: "Alpha", qty: 1, grp: "x" },
        Item { id: 2, name: "AlphaTwo", qty: 2, grp: "x" },
        Item { id: 3, name: "Beta", qty: 3, grp: "y" },
        Item { id: 4, name: "Avocado", qty: 4, grp: "y" },
    ]
}

fn program(query: &str) -> String {
    let mut source = String::new();
    source.push_str(
        "DEFINE CELL TYPE ItemRow (dim: 0, discrete: { id: u64, name: string, qty: u64, grp: string }, continuous: Float32[1]);\n",
    );
    source.push_str("DEFINE HYPERCELL TYPE Item (dim: 1, discrete: { }, continuous: Float32[1]);\n");
    source.push_str(
        "DEFINE MORPHISM ItemRowToItem: ItemRow -> Item USING PROJECTION { } AND MATRIX [[1.0]];\n",
    );
    for r in rows() {
        source.push_str(&format!(
            "INSERT CELL ItemRow({}) DISCRETE {{ id: {}, name: \"{}\", qty: {}, grp: \"{}\" }} CONTINUOUS [1.0];\n",
            r.id, r.id, r.name, r.qty, r.grp
        ));
        source.push_str(&format!(
            "INSERT HYPERCELL Item({}) OVER BOUNDARY [ItemRow({})] DISCRETE {{ }} CONTINUOUS [1.0];\n",
            1000 + r.id,
            r.id
        ));
    }
    source.push_str(query);
    source
}

fn ids(output: &sheaf_app::model::QueryOutput) -> Vec<i64> {
    output
        .rows
        .iter()
        .map(|row| match row[0] {
            Value::Int(v) => v,
            ref other => panic!("an integer id is required, found {other:?}"),
        })
        .collect()
}

#[test]
fn intersect_as_and_returns_the_expected_ids() {
    // INTERSECT of `qty >= 2` and `qty <= 3` over one type is one AND.
    let query = "MATCH HYPERCELL i: Item OVER (r: ItemRow) \
WHERE r.qty >= 2 AND r.qty <= 3 \
SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) \
EMIT SECTION { r.id };";
    let output = execute_bulk(&program(query)).expect("the AND intersect must execute");

    let expected: Vec<i64> = rows()
        .iter()
        .filter(|r| r.qty >= 2 && r.qty <= 3)
        .map(|r| r.id)
        .collect();
    assert_eq!(expected, vec![2, 3], "the input table fixes the expectation");
    assert_eq!(ids(&output), expected);
}

#[test]
fn except_as_and_of_a_negation_returns_the_expected_ids() {
    // EXCEPT of `qty == 2` from `grp == "x"` is one AND with a negation.
    let query = "MATCH HYPERCELL i: Item OVER (r: ItemRow) \
WHERE r.grp == \"x\" AND NOT r.qty == 2 \
SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) \
EMIT SECTION { r.id };";
    let output = execute_bulk(&program(query)).expect("the negated AND must execute");

    let expected: Vec<i64> = rows()
        .iter()
        .filter(|r| r.grp == "x" && r.qty != 2)
        .map(|r| r.id)
        .collect();
    assert_eq!(expected, vec![1], "the input table fixes the expectation");
    assert_eq!(ids(&output), expected);
}

#[test]
fn score_band_as_half_open_range_returns_the_expected_ids() {
    // ZRANGEBYSCORE lo..hi is the half-open range [lo, hi + 1).
    let query = "MATCH HYPERCELL i: Item OVER (r: ItemRow) \
WHERE r.qty >= 2 AND r.qty < 4 \
SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) \
EMIT SECTION { r.id };";
    let output = execute_bulk(&program(query)).expect("the numeric band must execute");

    let expected: Vec<i64> = rows()
        .iter()
        .filter(|r| r.qty >= 2 && r.qty < 4)
        .map(|r| r.id)
        .collect();
    assert_eq!(expected, vec![2, 3], "the input table fixes the expectation");
    assert_eq!(ids(&output), expected);
}

#[test]
fn lexicographic_band_as_string_range_returns_the_expected_ids() {
    // ZRANGEBYLEX [Alpha [Alphb is the half-open string range [Alpha, Alphb).
    let query = "MATCH HYPERCELL i: Item OVER (r: ItemRow) \
WHERE r.name >= \"Alpha\" AND r.name < \"Alphb\" \
SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) \
EMIT SECTION { r.id };";
    let output = execute_bulk(&program(query)).expect("the lexicographic band must execute");

    let expected: Vec<i64> = rows()
        .iter()
        .filter(|r| r.name >= "Alpha" && r.name < "Alphb")
        .map(|r| r.id)
        .collect();
    assert_eq!(expected, vec![1, 2], "the input table fixes the expectation");
    assert_eq!(ids(&output), expected);
}
