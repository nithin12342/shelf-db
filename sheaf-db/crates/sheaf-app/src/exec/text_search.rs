// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/text_search.rs - BM25 ranking and snippets for G41 over a term index
// built from the input documents. Term frequency and document frequency come
// from the documents, never from a constant table.

use std::collections::{BTreeMap, BTreeSet};

/// Tokenize text to lowercase alphanumeric terms.
pub fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(|token| token.to_lowercase())
        .collect()
}

/// Text index over a set of documents.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextIndex {
    pub documents: Vec<Vec<String>>,
    pub postings: BTreeMap<String, BTreeSet<usize>>,
}

impl TextIndex {
    pub fn build(documents: &[&str]) -> Self {
        let mut doc_tokens = Vec::new();
        let mut postings: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for (index, document) in documents.iter().enumerate() {
            let tokens = tokenize(document);
            for token in &tokens {
                postings.entry(token.clone()).or_default().insert(index);
            }
            doc_tokens.push(tokens);
        }
        Self { documents: doc_tokens, postings }
    }

    pub fn document_count(&self) -> usize {
        self.documents.len()
    }

    pub fn document_frequency(&self, term: &str) -> usize {
        self.postings.get(term).map_or(0, |set| set.len())
    }

    pub fn term_frequency(&self, doc: usize, term: &str) -> usize {
        self.documents
            .get(doc)
            .map_or(0, |tokens| tokens.iter().filter(|token| token.as_str() == term).count())
    }

    /// BM25 score for one query over every document. k1 and b are the usual
    /// saturation and length-normalisation parameters.
    pub fn bm25(&self, query: &str, k1: f64, b: f64) -> Vec<f64> {
        let query_terms = tokenize(query);
        let total_docs = self.document_count() as f64;
        if total_docs == 0.0 {
            return Vec::new();
        }
        let average_length = self.documents.iter().map(|d| d.len()).sum::<usize>() as f64
            / total_docs;
        (0..self.documents.len())
            .map(|doc| {
                let doc_len = self.documents[doc].len() as f64;
                query_terms
                    .iter()
                    .map(|term| {
                        let tf = self.term_frequency(doc, term) as f64;
                        if tf == 0.0 {
                            return 0.0;
                        }
                        let df = self.document_frequency(term) as f64;
                        let idf = ((total_docs - df + 0.5) / (df + 0.5) + 1.0).ln();
                        idf * (tf * (k1 + 1.0))
                            / (tf + k1 * (1.0 - b + b * doc_len / average_length.max(1.0)))
                    })
                    .sum()
            })
            .collect()
    }

    /// Rank document indices by descending BM25 score.
    pub fn rank(&self, query: &str, k1: f64, b: f64) -> Vec<(usize, f64)> {
        let mut scores: Vec<(usize, f64)> =
            self.bm25(query, k1, b).into_iter().enumerate().collect();
        scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scores
    }
}

/// Build a snippet around the first match of `query` in `text`, bounded to
/// at most `width` characters.
pub fn snippet(text: &str, query: &str, width: usize) -> String {
    let lower = text.to_lowercase();
    let needle = query.to_lowercase();
    let position = lower.find(&needle).unwrap_or(0);
    let start = position.saturating_sub(width / 3);
    let chars: Vec<char> = text.chars().collect();
    let start_char = text[..start].chars().count();
    let end_char = (start_char + width).min(chars.len());
    chars[start_char..end_char].iter().collect()
}
