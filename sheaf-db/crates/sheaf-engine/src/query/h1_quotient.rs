// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/h1_quotient.rs - first cohomology quotient operator (MF-11).
//
// Wraps the verified H1 solver over one 1-cochain split into exact and
// harmonic parts. The result reports the obstruction norm and the number of
// edges used by the operator.

use sheaf_vcs::h1::{solve_h1, H1Solution};
use sheaf_vcs::least_squares::Complex1;

/// Engine-level result of one H1 quotient computation.
#[derive(Clone, Debug)]
pub struct H1Quotient {
    pub solution: H1Solution,
    pub vertices: usize,
    pub edges: usize,
}

/// Compute the H1 quotient of a real 1-cochain.
pub fn compute_h1(
    vertices: usize,
    edges: &[(usize, usize)],
    cochain: &[f32],
    tolerance: f32,
    max_iterations: usize,
) -> Result<H1Quotient, String> {
    let complex = Complex1::new(vertices, edges.to_vec()).map_err(|e| format!("{e:?}"))?;
    if cochain.len() != complex.edges.len() {
        return Err(format!(
            "H1 cochain length {} does not match {} edges",
            cochain.len(),
            complex.edges.len()
        ));
    }
    let solution = solve_h1(&complex, cochain, tolerance, max_iterations)
        .map_err(|e| format!("{e:?}"))?;
    Ok(H1Quotient { solution, vertices, edges: complex.edges.len() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cycle_cochain_has_a_nonzero_obstruction_norm() {
        let quotient = compute_h1(3, &[(0, 1), (1, 2), (2, 0)], &[1.0, 1.0, 1.0], 1e-6, 512)
            .expect("h1");
        assert_eq!(quotient.edges, 3);
        assert!(quotient.solution.residual_norm > 0.5);
    }
}
