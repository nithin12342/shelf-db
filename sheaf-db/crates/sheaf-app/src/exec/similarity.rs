// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/similarity.rs - fuzzy string similarity for G42: Levenshtein
// distance, character-trigram Jaccard, and token-set Jaccard.

/// Levenshtein edit distance over characters.
pub fn levenshtein(left: &str, right: &str) -> usize {
    let a: Vec<char> = left.chars().collect();
    let b: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        current[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            current[j + 1] = (previous[j + 1] + 1)
                .min(current[j] + 1)
                .min(previous[j] + cost);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

/// Character trigrams of one string, padded with two boundary markers.
pub fn trigrams(text: &str) -> Vec<String> {
    let chars: Vec<char> = format!("  {text} ").chars().collect();
    if chars.len() < 3 {
        return Vec::new();
    }
    (0..=chars.len() - 3)
        .map(|index| chars[index..index + 3].iter().collect())
        .collect()
}

/// Jaccard similarity between two sets of strings (or tokens).
pub fn jaccard(left: &[String], right: &[String]) -> f64 {
    let mut a: Vec<&String> = left.iter().collect();
    let mut b: Vec<&String> = right.iter().collect();
    a.sort();
    b.sort();
    a.dedup();
    b.dedup();
    let intersection = a.iter().filter(|item| b.contains(item)).count();
    let union = a.len() + b.len() - intersection;
    if union == 0 {
        1.0
    } else {
        intersection as f64 / union as f64
    }
}

/// Trigram Jaccard similarity in [0, 1].
pub fn trigram_jaccard(left: &str, right: &str) -> f64 {
    jaccard(&trigrams(left), &trigrams(right))
}

/// Token-set Jaccard over whitespace-separated lowercase tokens.
pub fn token_jaccard(left: &str, right: &str) -> f64 {
    let tokenize = |text: &str| -> Vec<String> {
        text.split_whitespace().map(|token| token.to_lowercase()).collect()
    };
    jaccard(&tokenize(left), &tokenize(right))
}
