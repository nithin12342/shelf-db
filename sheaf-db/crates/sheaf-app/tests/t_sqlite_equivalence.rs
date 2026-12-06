// Timestamp: 2026-12-06_18-35-37 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// t_sqlite_equivalence.rs - output equivalence against SQLite 3.44.4.
//
// Every test loads real rows from the TPC-H shaped CSV files in this
// repository into both engines, runs one query on each, and compares the
// result sets field by field. The expected value comes from SQLite.

mod sqlite_support;

use sheaf_app::topological::execute_bulk;
use sqlite_support::{
    compare, equivalent, grouped_amounts, load, quantile, sample_stddev, sql_script, sqlite,
    tql_program, Kind, CUSTOMER, LINEITEM, ORDERS, SOLVE,
};

#[test]
fn grouped_aggregate_matches_sqlite() {
    equivalent(
        "grouped aggregate",
        &CUSTOMER,
        &[Kind::Text, Kind::Int, Kind::Float],
        "SELECT c_segment, COUNT(c_id), SUM(c_balance) FROM customer GROUP BY c_segment ORDER BY c_segment;",
        &format!(
            "GROUP BY r.c_segment {SOLVE} EMIT SECTION {{ r.c_segment, COUNT(r.c_id), SUM(r.c_balance) }} ORDER BY r.c_segment;"
        ),
    );
}

#[test]
fn having_matches_sqlite() {
    equivalent(
        "having",
        &CUSTOMER,
        &[Kind::Text, Kind::Int],
        "SELECT c_segment, COUNT(c_id) FROM customer GROUP BY c_segment HAVING COUNT(c_id) >= 30 ORDER BY c_segment;",
        &format!(
            "GROUP BY r.c_segment {SOLVE} EMIT SECTION {{ r.c_segment, COUNT(r.c_id) }} HAVING COUNT(r.c_id) >= 30 ORDER BY r.c_segment;"
        ),
    );
}

#[test]
fn order_by_and_limit_matches_sqlite() {
    equivalent(
        "order by and limit",
        &LINEITEM,
        &[Kind::Int, Kind::Float],
        "SELECT l_id, l_price FROM lineitem ORDER BY l_price DESC, l_id ASC LIMIT 20;",
        &format!(
            "{SOLVE} EMIT SECTION {{ r.l_id, r.l_price }} ORDER BY r.l_price DESC, r.l_id LIMIT 20;"
        ),
    );
}

#[test]
fn arithmetic_expression_matches_sqlite() {
    equivalent(
        "arithmetic",
        &LINEITEM,
        &[Kind::Int, Kind::Float],
        "SELECT l_id, l_quantity * l_price FROM lineitem WHERE l_order = 1 ORDER BY l_id;",
        &format!(
            "WHERE r.l_order == 1 {SOLVE} EMIT SECTION {{ r.l_id, r.l_quantity * r.l_price }} ORDER BY r.l_id;"
        ),
    );
}

#[test]
fn like_matches_sqlite() {
    equivalent(
        "like",
        &CUSTOMER,
        &[Kind::Int, Kind::Text],
        "SELECT c_id, c_name FROM customer WHERE c_name LIKE 'C1%' ORDER BY c_id;",
        &format!(
            "WHERE r.c_name LIKE \"C1%\" {SOLVE} EMIT SECTION {{ r.c_id, r.c_name }} ORDER BY r.c_id;"
        ),
    );
}

#[test]
fn count_distinct_matches_sqlite() {
    equivalent(
        "count distinct",
        &ORDERS,
        &[Kind::Text, Kind::Int],
        "SELECT o_status, COUNT(DISTINCT o_customer) FROM orders GROUP BY o_status ORDER BY o_status;",
        &format!(
            "GROUP BY r.o_status {SOLVE} EMIT SECTION {{ r.o_status, COUNT(DISTINCT r.o_customer) }} ORDER BY r.o_status;"
        ),
    );
}

#[test]
fn aggregate_expression_matches_sqlite() {
    equivalent(
        "aggregate expression",
        &CUSTOMER,
        &[Kind::Text, Kind::Float],
        "SELECT c_segment, SUM(c_balance) / COUNT(c_id) FROM customer GROUP BY c_segment ORDER BY c_segment;",
        &format!(
            "GROUP BY r.c_segment {SOLVE} EMIT SECTION {{ r.c_segment, SUM(r.c_balance) / COUNT(r.c_id) }} ORDER BY r.c_segment;"
        ),
    );
}

#[test]
fn global_aggregate_matches_sqlite() {
    equivalent(
        "global aggregate",
        &CUSTOMER,
        &[Kind::Int, Kind::Float, Kind::Float, Kind::Float, Kind::Float],
        "SELECT COUNT(c_id), SUM(c_balance), MIN(c_balance), MAX(c_balance), AVG(c_balance) FROM customer;",
        &format!(
            "{SOLVE} EMIT SECTION {{ COUNT(r.c_id), SUM(r.c_balance), MIN(r.c_balance), MAX(r.c_balance), AVG(r.c_balance) }};"
        ),
    );
}

/// MEDIAN, STDDEV, and QUANTILE have no SQLite built-in. The expected value
/// comes from the raw rows that SQLite returns, so the input still comes from
/// the reference engine and the definition is stated in this file.
#[test]
fn median_stddev_and_quantile_match_sqlite_rows() {
    let rows = load(&CUSTOMER);
    let raw = sqlite(&sql_script(
        &CUSTOMER,
        &rows,
        "SELECT c_segment, c_balance FROM customer ORDER BY c_segment, c_balance;",
    ));
    let groups = grouped_amounts(&raw);
    let expected: Vec<Vec<String>> = groups
        .iter()
        .map(|(key, values)| {
            vec![
                key.clone(),
                format!("{}", quantile(values, 0.5)),
                format!("{}", sample_stddev(values)),
                format!("{}", quantile(values, 0.25)),
            ]
        })
        .collect();
    let program = tql_program(
        &CUSTOMER,
        &rows,
        &format!(
            "GROUP BY r.c_segment {SOLVE} EMIT SECTION {{ r.c_segment, MEDIAN(r.c_balance), STDDEV(r.c_balance), QUANTILE(r.c_balance, 0.25) }} ORDER BY r.c_segment;"
        ),
    );
    let out = execute_bulk(&program).expect("the distribution aggregates must execute");
    compare(
        "distribution aggregates",
        &[Kind::Text, Kind::Float, Kind::Float, Kind::Float],
        &out,
        &expected,
    );
}
