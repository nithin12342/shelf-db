// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D1. Real struct expansions of the three macros.
//
// Traceability: REQ-D1 -> SPEC-D1 -> FILE-D1 -> SHEAF_STALK -> VERIFY-D1.

use sheaf_kernel_macros::{pullback_sieve, sheaf_morphism, SheafStalk};

/// A small real record with three different field alignments.
#[repr(C)]
#[derive(SheafStalk, Debug, Clone, Copy, PartialEq)]
struct OrderCell {
    order_key: u64,
    quantity: f32,
    flag: u8,
}

/// A second record with a different alignment sequence.
#[repr(C)]
#[derive(SheafStalk, Debug)]
struct MixedCell {
    flag: u8,
    price: f64,
    part_key: u32,
}

#[sheaf_morphism(dim = 3)]
fn so3_generator(_params: &[f32; 4]) -> f32 {
    1.0
}

#[sheaf_morphism(dim = 2)]
fn so2_generator(_params: &[f32; 4]) -> f32 {
    1.0
}

#[pullback_sieve(bits = [0, 3, 6], mask = 0x40)]
fn wire_incidence(_left: u64, _right: u64) -> u64 {
    0
}

#[test]
fn derive_emits_alignment_and_soa_offsets() {
    use order_cell_sheaf_stalk as layout;

    assert_eq!(OrderCell::SHEAF_ALIGN, 64usize);
    assert_eq!(OrderCell::SHEAF_FIELD_COUNT, 3usize);
    assert_eq!(layout::ALIGNMENT, 64usize);
    assert_eq!(layout::SIZES, [8usize, 4usize, 1usize]);
    assert_eq!(layout::ALIGNS, [8usize, 4usize, 1usize]);
    assert_eq!(layout::SOA_STRIDES, layout::SIZES);
    assert_eq!(layout::OFFSETS, [0usize, 8usize, 12usize]);
    assert_eq!(layout::STRUCT_SIZE, 16usize);
    assert_eq!(layout::field_offset(2), 12usize);
    assert_eq!(OrderCell::sheaf_field_offset(1), 8usize);
    assert!(layout::layout_is_valid());
    assert!(OrderCell::sheaf_alignment_is_valid());

    // Compare the generated table with offsets that rustc computes itself.
    assert_eq!(layout::OFFSETS[0], std::mem::offset_of!(OrderCell, order_key));
    assert_eq!(layout::OFFSETS[1], std::mem::offset_of!(OrderCell, quantity));
    assert_eq!(layout::OFFSETS[2], std::mem::offset_of!(OrderCell, flag));
    assert_eq!(
        std::mem::align_of::<OrderCellAligned64>(),
        64usize
    );
    assert_eq!(
        std::mem::size_of::<OrderCellAligned64>() % 64usize,
        0usize
    );
}

#[test]
fn derive_handles_padding_before_a_wider_field() {
    use mixed_cell_sheaf_stalk as layout;
    assert_eq!(layout::ALIGNS, [1usize, 8usize, 4usize]);
    assert_eq!(layout::OFFSETS, [0usize, 8usize, 16usize]);
    assert_eq!(layout::OFFSETS[0], std::mem::offset_of!(MixedCell, flag));
    assert_eq!(layout::OFFSETS[1], std::mem::offset_of!(MixedCell, price));
    assert_eq!(layout::OFFSETS[2], std::mem::offset_of!(MixedCell, part_key));
    assert!(layout::layout_is_valid());
}

#[test]
fn cayley_so3_coefficients_form_a_closed_form_rotation() {
    use so3_generator_cayley as cayley;

    assert!(cayley::is_closed_form());
    assert_eq!(cayley::DIMENSION, 3usize);
    assert_eq!(cayley::COEFFICIENT_COUNT, 9usize);
    assert_eq!(cayley::GENERATOR_COUNT, 3usize);
    assert_eq!(cayley::SCALE_INDEX, 3usize);

    let params = [1.0f32, 2.0f32, 3.0f32, 0.25f32];
    let (numerators, divisor) = cayley::rational_coefficients(&params);
    let x = params[0] * params[3];
    let y = params[1] * params[3];
    let z = params[2] * params[3];
    let expected_denominator = 1.0f32 + x * x + y * y + z * z;
    assert!((divisor - expected_denominator).abs() < 1e-6);
    assert!((numerators[0] - (1.0 + x * x - y * y - z * z)).abs() < 1e-6);
    assert!((numerators[4] - (1.0 - x * x + y * y - z * z)).abs() < 1e-6);
    assert!((numerators[8] - (1.0 - x * x - y * y + z * z)).abs() < 1e-6);

    let matrix = cayley::cayley_matrix(&params);
    for i in 0..9usize {
        assert!((matrix[i] - numerators[i] / divisor).abs() < 1e-6);
    }
    // R^T R is the identity for a Cayley rotation.
    for col in 0..3usize {
        for row in 0..3usize {
            let mut dot = 0.0f32;
            for k in 0..3usize {
                dot += matrix[k * 3 + col] * matrix[k * 3 + row];
            }
            let expected = if col == row { 1.0f32 } else { 0.0f32 };
            assert!((dot - expected).abs() < 1e-5, "column {col}, row {row}");
        }
    }
    // The annotated function is unchanged.
    assert_eq!(so3_generator(&params), 1.0f32);
}

#[test]
fn cayley_so2_matrix_is_a_rotation() {
    use so2_generator_cayley as cayley;
    assert_eq!(cayley::DIMENSION, 2usize);
    assert_eq!(cayley::COEFFICIENT_COUNT, 4usize);

    let zero = cayley::cayley_matrix(&[0.0, 0.0, 0.0, 1.0]);
    assert_eq!(zero, [1.0, 0.0, 0.0, 1.0]);

    let params = [1.0f32, 0.0, 0.0, 0.5];
    let m = cayley::cayley_matrix(&params);
    let determinant = m[0] * m[3] - m[1] * m[2];
    assert!((determinant - 1.0).abs() < 1e-6);
    let norm = m[0] * m[0] + m[2] * m[2];
    assert!((norm - 1.0).abs() < 1e-6);
    assert_eq!(so2_generator(&params), 1.0f32);
}

#[test]
fn pullback_sieve_wires_the_incidence_mask() {
    use wire_incidence_pullback_sieve as sieve;
    let expected = (1u64 << 0) | (1u64 << 3) | (1u64 << 6);

    assert_eq!(sieve::BIT_COUNT, 3usize);
    assert_eq!(sieve::BITS, [0u32, 3u32, 6u32]);
    assert_eq!(sieve::INCIDENCE_MASK, expected);
    assert_eq!(sieve::wire(u64::MAX), expected);
    assert_eq!(sieve::sieve(0b1001u64, 0b1010u64), 1u64 << 3);
    assert_eq!(sieve::selected_count(u64::MAX), 3u32);
    assert!(sieve::has(expected, 3));
    assert!(!sieve::has(expected, 4));
    assert_eq!(wire_incidence(0b1001, 0b1010), 0);
}
