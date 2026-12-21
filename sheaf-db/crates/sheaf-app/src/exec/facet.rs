// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/facet.rs - multi-pipeline facet for G33. One input row set feeds
// several named pipelines; each pipeline returns its own output and order.

/// One facet pipeline: a name and a projection function over the input rows.
pub struct Facet<'a, T, R> {
    pub name: &'a str,
    pub run: Box<dyn Fn(&[T]) -> Vec<R> + 'a>,
}

/// One facet output: the pipeline name and its rows.
#[derive(Clone, Debug, PartialEq)]
pub struct FacetOutput<R> {
    pub name: String,
    pub rows: Vec<R>,
}

/// Run every facet pipeline over the same input rows in declaration order.
pub fn facet<T, R>(rows: &[T], pipelines: Vec<Facet<'_, T, R>>) -> Vec<FacetOutput<R>> {
    pipelines
        .into_iter()
        .map(|pipeline| FacetOutput {
            name: pipeline.name.to_owned(),
            rows: (pipeline.run)(rows),
        })
        .collect()
}
