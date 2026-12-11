// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D1. Attribute `sheaf_morphism`.
//
// The attribute keeps the annotated function unchanged. It emits a companion
// module with the closed-form Cayley numerator polynomials and their common
// denominator. The caller gets rational coefficients with no solver and no
// matrix inversion at run time.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{parse_macro_input, token, Ident as SynIdent, ItemFn, LitInt, Result};

/// Arguments of `#[sheaf_morphism(dim = 2 | 3)]`.
struct CayleyArgs {
    dimension: u8,
}

impl Parse for CayleyArgs {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.is_empty() {
            return Ok(Self { dimension: 3 });
        }
        let key: SynIdent = input.parse()?;
        if key != "dim" {
            return Err(syn::Error::new_spanned(key, "expected `dim`"));
        }
        let _eq: token::Eq = input.parse()?;
        let value: LitInt = input.parse()?;
        let dimension: u8 = value.base10_parse()?;
        if dimension != 2 && dimension != 3 {
            return Err(syn::Error::new_spanned(
                value,
                "Cayley closed forms exist for dimension 2 and 3 only",
            ));
        }
        if !input.is_empty() {
            return Err(syn::Error::new(input.span(), "unexpected tokens after dimension"));
        }
        Ok(Self { dimension })
    }
}

/// Expand `#[sheaf_morphism]` on a function.
pub(crate) fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as CayleyArgs);
    let function = parse_macro_input!(item as ItemFn);
    let function_name = function.sig.ident.clone();
    let module = format_ident!("{}_cayley", function_name);
    let dimension = args.dimension as usize;
    let count = if dimension == 2 { 4usize } else { 9usize };
    let numerators = numerator_expressions(dimension);

    quote! {
        #function

        #[allow(non_snake_case)]
        pub mod #module {
            /// Dimension of the generated rotation.
            pub const DIMENSION: usize = #dimension;
            /// Number of row-major matrix coefficients.
            pub const COEFFICIENT_COUNT: usize = #count;
            /// Number of generator components in `params[0..3]`.
            pub const GENERATOR_COUNT: usize = 3;
            /// Index of the scale component in `params`.
            pub const SCALE_INDEX: usize = 3;
            /// The coefficients come from a closed form, not an iterative solve.
            pub const fn is_closed_form() -> bool { true }

            /// The common denominator of the Cayley rational form.
            pub fn denominator(params: &[f32; 4]) -> f32 {
                let x = params[0] * params[3];
                if #dimension == 2 {
                    1.0 + x * x
                } else {
                    let y = params[1] * params[3];
                    let z = params[2] * params[3];
                    1.0 + x * x + y * y + z * z
                }
            }

            /// Numerator polynomials and their common denominator.
            pub fn rational_coefficients(params: &[f32; 4]) -> ([f32; #count], f32) {
                let x = params[0] * params[3];
                let y = params[1] * params[3];
                let z = params[2] * params[3];
                let numerators: [f32; #count] = [#(#numerators),*];
                (numerators, denominator(params))
            }

            /// The rotation matrix in row-major order.
            pub fn cayley_matrix(params: &[f32; 4]) -> [f32; #count] {
                let (numerators, divisor) = rational_coefficients(params);
                let mut out = [0.0f32; #count];
                let mut index = 0usize;
                while index < #count {
                    out[index] = numerators[index] / divisor;
                    index += 1;
                }
                out
            }
        }
    }
    .into()
}

/// Build the row-major numerator expressions for the requested dimension.
fn numerator_expressions(dimension: usize) -> Vec<TokenStream2> {
    if dimension == 2 {
        vec![
            quote! { 1.0 - x * x },
            quote! { -2.0 * x },
            quote! { 2.0 * x },
            quote! { 1.0 - x * x },
        ]
    } else {
        vec![
            quote! { 1.0 + x * x - y * y - z * z },
            quote! { 2.0 * (x * y - z) },
            quote! { 2.0 * (x * z + y) },
            quote! { 2.0 * (x * y + z) },
            quote! { 1.0 - x * x + y * y - z * z },
            quote! { 2.0 * (y * z - x) },
            quote! { 2.0 * (x * z - y) },
            quote! { 2.0 * (y * z + x) },
            quote! { 1.0 - x * x - y * y + z * z },
        ]
    }
}
