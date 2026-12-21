// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/sequence.rs - complex event sequence matcher for G43
// (MATCH_RECOGNIZE). A pattern is a list of predicates over event labels and
// values. The matcher returns every start index of a matching window.

/// One pattern step with an optional numeric predicate.
#[derive(Clone, Debug)]
pub struct Step {
    pub label: Option<String>,
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,
}

impl Step {
    pub fn label(name: &str) -> Self {
        Self { label: Some(name.to_owned()), min_value: None, max_value: None }
    }

    pub fn range(min: f64, max: f64) -> Self {
        Self { label: None, min_value: Some(min), max_value: Some(max) }
    }

    pub fn matches(&self, label: &str, value: f64) -> bool {
        self.label.as_deref().map_or(true, |wanted| wanted == label)
            && self.min_value.map_or(true, |min| value >= min)
            && self.max_value.map_or(true, |max| value <= max)
    }
}

/// Find every start index where the ordered events match the full pattern.
pub fn match_sequence(events: &[(&str, f64)], pattern: &[Step]) -> Vec<usize> {
    if pattern.is_empty() || pattern.len() > events.len() {
        return Vec::new();
    }
    (0..=events.len() - pattern.len())
        .filter(|start| {
            pattern
                .iter()
                .enumerate()
                .all(|(offset, step)| step.matches(events[start + offset].0, events[start + offset].1))
        })
        .collect()
}
