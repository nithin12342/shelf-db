//! queries - the frozen current-benchmark query set.
//! Timestamp: 2026-11-29_17-12-16 +05:30.

/// One query with its identifier and SQL text.
pub struct Query {
    pub id: &'static str,
    pub sql: &'static str,
}

/// The four queries used by the current benchmark cycle.
pub fn all() -> Vec<Query> {
    vec![
        Query {
            id: "A-Q01",
            sql: "SELECT c_name FROM customer WHERE c_id = 42",
        },
        Query {
            id: "A-Q03",
            sql: "SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5",
        },
        Query {
            id: "A-Q09",
            sql: "SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20",
        },
        Query {
            id: "A-Q10",
            sql: "SELECT o.o_id, c.c_name FROM orders o INNER JOIN customer c ON o.o_customer = c.c_id WHERE o.o_total > 250000",
        },
    ]
}

/// Map a corpus identifier to the identifier in an older result file.
pub fn legacy_id(id: &str) -> &'static str {
    match id {
        "A-Q01" => "Q01",
        "A-Q03" => "Q05",
        "A-Q09" => "Q14",
        "A-Q10" => "Q10",
        _ => "",
    }
}
