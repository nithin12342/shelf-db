//! checksum - canonical row representation and content hash.
//! Timestamp: 2026-11-29_17-12-16 +05:30.

use serde_json::Value;

/// Read the first scalar value out of a typed cell.
fn cell_text(cell: &Value) -> String {
    match cell {
        Value::Object(map) => map
            .values()
            .next()
            .map(scalar_text)
            .unwrap_or_else(|| "null".to_string()),
        other => scalar_text(other),
    }
}

fn scalar_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                if f.fract() == 0.0 && (f.abs()) < 1e15 {
                    format!("{}", f as i64)
                } else {
                    format!("{:.4}", f)
                }
            } else {
                n.to_string()
            }
        }
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        other => other.to_string(),
    }
}

/// Build the canonical text for one result row set and hash it.
pub fn of_rows(rows: &Value) -> (String, String) {
    let mut lines: Vec<String> = Vec::new();
    if let Some(array) = rows.as_array() {
        for row in array {
            if let Some(cells) = row.as_array() {
                let text = cells
                    .iter()
                    .map(cell_text)
                    .collect::<Vec<_>>()
                    .join("|");
                lines.push(text);
            }
        }
    }
    lines.sort();
    let canonical = lines.join("\n");
    let hash = blake3::hash(canonical.as_bytes()).to_hex().to_string();
    (canonical, hash)
}

#[cfg(test)]
mod tests {
    use super::of_rows;
    use serde_json::json;

    #[test]
    fn canonical_rows_are_sorted_and_hashed() {
        let rows = json!([[{"Int": 2}, {"Text": "B"}], [{"Int": 1}, {"Text": "A"}]]);
        let (canonical, hash) = of_rows(&rows);
        assert_eq!(canonical, "1|A\n2|B");
        assert_eq!(hash.len(), 64);
        let again = of_rows(&rows);
        assert_eq!(hash, again.1);
    }
}
