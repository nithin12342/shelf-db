// Canonical six queries in q. The table `quotes` holds i, price, size for the
// same 100000 rows that ShelfDB stored. Expected row counts are stated so a
// wrong shape fails the run instead of reporting a number.
// Timestamp: 2026-12-01_21-30-00 +05:30

pub struct Query {
    pub name: &'static str,
    pub text: &'static str,
    pub expected_rows: usize,
    pub result: &'static str,
}

pub const QUERIES: [Query; 6] = [
    Query {
        name: "window",
        text: "0! select price:avg price, size:sum size by bucket:i div 60 from quotes",
        expected_rows: 1667,
        result: "window",
    },
    Query {
        name: "slice",
        text: "select price:avg price, size:sum size from quotes where i>=900, i<4500",
        expected_rows: 1,
        result: "slice",
    },
    Query {
        name: "point",
        text: "select price, size from quotes where i=2535",
        expected_rows: 1,
        result: "point",
    },
    Query {
        name: "scan",
        text: "select price:avg price from quotes",
        expected_rows: 1,
        result: "scan",
    },
    Query {
        name: "single-groupby-1-1-1",
        text: "0! select price:avg price by bucket:i div 60 from quotes where i>=0, i<3600",
        expected_rows: 60,
        result: "single",
    },
    Query {
        name: "lastpoint",
        text: "select from quotes where i=max i",
        expected_rows: 1,
        result: "lastpoint",
    },
];
