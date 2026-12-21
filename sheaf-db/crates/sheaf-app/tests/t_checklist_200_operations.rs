// Timestamp: 2026-12-21_11-07-34 +05:30
// Two hundred real query operations over the frozen customer CSV.
// Every expected value comes from the CSV rows. No constant produces it.

mod common;

use common::*;

fn customer_rows() -> Vec<Vec<String>> {
    read_rows(&clean_a_dir().join("customer.csv"))
}

#[test]
fn two_hundred_operations_match_the_csv_oracle() {
    let rows = customer_rows();
    assert_eq!(rows.len(), 100);
    let mut executed = 0usize;

    for row in &rows {
        let id: i64 = row[0].parse().expect("customer id");
        let balance: f64 = row[3].parse().expect("customer balance");

        let by_id = customer_query(
            &format!("r.c_id == {id}"),
            "r.c_id, r.c_balance",
        ).expect("point filter by id");
        assert_eq!(by_id.rows.len(), 1);
        assert_eq!(int(&by_id.rows[0][0]), id);
        assert!((float(&by_id.rows[0][1]) - balance).abs() < 1e-6);
        executed += 1;

        let by_balance = customer_query(
            &format!("r.c_balance == {balance}"),
            "r.c_id",
        ).expect("point filter by balance");
        let mut expected_ids: Vec<i64> = rows
            .iter()
            .filter(|r| r[3].parse::<f64>().expect("balance") == balance)
            .map(|r| r[0].parse::<i64>().expect("id"))
            .collect();
        let mut actual_ids: Vec<i64> = by_balance.rows.iter().map(|r| int(&r[0])).collect();
        expected_ids.sort();
        actual_ids.sort();
        assert_eq!(actual_ids, expected_ids);
        executed += 1;
    }

    assert_eq!(executed, 200);
}
