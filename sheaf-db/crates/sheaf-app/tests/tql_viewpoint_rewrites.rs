// Timestamp: 2026-12-06_16-02-51 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Top commit: 46521af42cc1880d9995124ee29dedf13ebde3c8
//
// Prove the viewpoint-mismatch rewrites from
// TQL_VIEWPOINT_VS_GENUINE_LACK_2026-12-06_16-02-51.md.
//
// Each test builds one program over a fixed input table and calls the
// production `topological::execute_bulk` path. The expected value is derived
// from the input rows in the same file, not from the query text. The rewrite
// forms covered here are the ones the earlier execution test does not cover:
// IN as an OR chain, NOT IN as an AND of ne, prefix LIKE as a byte range,
// HAVING on a group key folded into WHERE, and UNION ALL of two same-type
// predicates as one OR.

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
fn in_list_as_or_chain_returns_the_expected_ids() {
    // IN (1, 3) is rewritten as an OR chain.
    let query = "MATCH HYPERCELL i: Item OVER (r: ItemRow) \
WHERE r.qty == 1 OR r.qty == 3 \
SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) \
EMIT SECTION { r.id };";
    let output = execute_bulk(&program(query)).expect("the OR chain must execute");

    let expected: Vec<i64> = rows()
        .iter()
        .filter(|r| r.qty == 1 || r.qty == 3)
        .map(|r| r.id)
        .collect();
    assert_eq!(expected, vec![1, 3], "the input table fixes the expectation");
    assert_eq!(ids(&output), expected);
}

#[test]
fn not_in_as_and_of_ne_returns_the_expected_ids() {
    // NOT IN (1, 2) is rewritten as an AND of two `!=` comparisons.
    let query = "MATCH HYPERCELL i: Item OVER (r: ItemRow) \
WHERE r.qty != 1 AND r.qty != 2 \
SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) \
EMIT SECTION { r.id };";
    let output = execute_bulk(&program(query)).expect("the AND of ne must execute");

    let expected: Vec<i64> = rows()
        .iter()
        .filter(|r| r.qty != 1 && r.qty != 2)
        .map(|r| r.id)
        .collect();
    assert_eq!(expected, vec![3, 4], "the input table fixes the expectation");
    assert_eq!(ids(&output), expected);
}

#[test]
fn prefix_like_as_byte_range_returns_the_expected_ids() {
    // LIKE 'A%' is rewritten as the half-open byte range [A, B).
    let query = "MATCH HYPERCELL i: Item OVER (r: ItemRow) \
WHERE r.name >= \"A\" AND r.name < \"B\" \
SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) \
EMIT SECTION { r.id };";
    let output = execute_bulk(&program(query)).expect("the byte range must execute");

    let expected: Vec<i64> = rows()
        .iter()
        .filter(|r| r.name.starts_with('A'))
        .map(|r| r.id)
        .collect();
    assert_eq!(expected, vec![1, 2, 4], "Alpha, AlphaTwo, and Avocado start with A");
    assert_eq!(ids(&output), expected);
}

#[test]
fn having_on_a_group_key_folds_into_where() {
    // HAVING grp == "x" is folded into WHERE because the key is built
    // from the row before the fold.
    let query = "MATCH HYPERCELL i: Item OVER (r: ItemRow) \
WHERE r.grp == \"x\" GROUP BY r.grp \
SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) \
EMIT SECTION { r.grp, COUNT(r.id) };";
    let output = execute_bulk(&program(query)).expect("the folded HAVING must execute");

    let expected_count = rows().iter().filter(|r| r.grp == "x").count() as i64;
    assert_eq!(expected_count, 2, "the input table fixes the expectation");
    assert_eq!(output.rows.len(), 1);
    assert_eq!(output.rows[0][0], Value::Text("x".to_string()));
    assert_eq!(output.rows[0][1], Value::Int(expected_count));
}

#[test]
fn union_all_of_two_predicates_as_one_or_returns_the_expected_ids() {
    // UNION ALL of `qty < 2` and `qty > 3` over one type is one OR.
    let query = "MATCH HYPERCELL i: Item OVER (r: ItemRow) \
WHERE r.qty < 2 OR r.qty > 3 \
SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) \
EMIT SECTION { r.id };";
    let output = execute_bulk(&program(query)).expect("the OR union must execute");

    let expected: Vec<i64> = rows()
        .iter()
        .filter(|r| r.qty < 2 || r.qty > 3)
        .map(|r| r.id)
        .collect();
    assert_eq!(expected, vec![1, 4], "the input table fixes the expectation");
    assert_eq!(ids(&output), expected);
}
