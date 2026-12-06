// Timestamp: 2026-12-06_18-10-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// string_pred.rs - bounded string predicates for the Topological Query
// Language (TQL) executor. LIKE supports the two wildcards `%` and `_`.
// A pattern with another construct returns false, never a fabricated true.

/// Match one text value against a LIKE pattern.
///
/// `%` matches any run of characters, including the empty run. `_` matches
/// exactly one character. Every other character matches itself. The match is
/// case sensitive unless `case_insensitive` is set.
pub fn like(text: &str, pattern: &str, case_insensitive: bool) -> bool {
    let (text, pattern) = if case_insensitive {
        (text.to_ascii_lowercase(), pattern.to_ascii_lowercase())
    } else {
        (text.to_string(), pattern.to_string())
    };
    let text: Vec<char> = text.chars().collect();
    let pattern: Vec<char> = pattern.chars().collect();
    // dp[j] is true when the text prefix read so far matches pattern[0..j].
    let mut dp = vec![false; pattern.len() + 1];
    dp[0] = true;
    for j in 1..=pattern.len() {
        if pattern[j - 1] == '%' {
            dp[j] = dp[j - 1];
        }
    }
    for ch in text {
        let mut next = vec![false; pattern.len() + 1];
        for j in 1..=pattern.len() {
            next[j] = match pattern[j - 1] {
                '%' => next[j - 1] || dp[j],
                '_' => dp[j - 1],
                literal => dp[j - 1] && ch == literal,
            };
        }
        dp = next;
    }
    dp[pattern.len()]
}
