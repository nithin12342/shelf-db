// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// frontier_model - turn flat customer, orders, and lineitem rows into the
// incidence input of the existing frontier API. Vertex order is customers,
// then orders, then line items. Every reference must resolve; a missing key
// is a named error and never a silently dropped edge.

use super::table::{column_index, find, lit_int, FlatTable};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct FrontierModel {
    pub vertex_count: usize,
    pub edges: Vec<(usize, usize)>,
    pub seeds: Vec<usize>,
}

/// Build the incidence model for one named source relation.
pub fn build(source: &str, tables: &[FlatTable]) -> Result<FrontierModel, String> {
    let customers = find(tables, "customer")?;
    let orders = find(tables, "orders")?;
    let lineitems = find(tables, "lineitem")?;

    let customer_id = column_index(customers, "id")?;
    let order_id = column_index(orders, "id")?;
    let order_customer = column_index(orders, "customer")?;
    let line_order = column_index(lineitems, "orderkey")?;

    let mut customer_vertex = HashMap::new();
    for (index, row) in customers.rows.iter().enumerate() {
        let id = lit_int(&row[customer_id])
            .ok_or_else(|| format!("customer row {index} has no integer id"))?;
        if customer_vertex.insert(id, index).is_some() {
            return Err(format!("duplicate customer id {id}"));
        }
    }

    let order_offset = customers.rows.len();
    let line_offset = order_offset + orders.rows.len();
    let vertex_count = line_offset + lineitems.rows.len();
    let mut edges = Vec::new();
    let mut order_vertex = HashMap::new();

    for (index, row) in orders.rows.iter().enumerate() {
        let id = lit_int(&row[order_id])
            .ok_or_else(|| format!("orders row {index} has no integer id"))?;
        let parent = lit_int(&row[order_customer])
            .ok_or_else(|| format!("orders row {index} has no integer customer key"))?;
        let parent_vertex = *customer_vertex
            .get(&parent)
            .ok_or_else(|| format!("orders row {index} references unknown customer id {parent}"))?;
        if order_vertex.insert(id, order_offset + index).is_some() {
            return Err(format!("duplicate order id {id}"));
        }
        edges.push((order_offset + index, parent_vertex));
    }

    for (index, row) in lineitems.rows.iter().enumerate() {
        let key = lit_int(&row[line_order])
            .ok_or_else(|| format!("lineitem row {index} has no integer order key"))?;
        let parent = *order_vertex
            .get(&key)
            .ok_or_else(|| format!("lineitem row {index} references unknown order key {key}"))?;
        edges.push((line_offset + index, parent));
    }

    let source = source.to_ascii_lowercase();
    let seeds = match source.as_str() {
        "customer" => (0..order_offset).collect(),
        "orders" => (order_offset..line_offset).collect(),
        "lineitem" => (line_offset..vertex_count).collect(),
        other => {
            return Err(format!(
                "unsupported frontier source '{other}': expected customer, orders, or lineitem"
            ));
        }
    };

    Ok(FrontierModel { vertex_count, edges, seeds })
}
