// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D1. Attribute `pullback_sieve`.
//
// The attribute emits compile-time incidence wiring. A bit list becomes one
// u64 mask constant. The sieve intersects two incidence words and keeps only
// the wired bits. No mask is built on the heap at run time.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{parse_macro_input, token, Expr, ExprArray, ExprLit, ItemFn, Lit, LitInt, Result};

/// Arguments: `bits = [0, 3, 7]` or `mask = 0x9`.
struct SieveArgs {
    bits: Vec<u32>,
    mask: u64,
}

impl Parse for SieveArgs {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut bits = Vec::new();
        let mut mask = 0u64;
        while !input.is_empty() {
            let key: syn::Ident = input.parse()?;
            let _eq: token::Eq = input.parse()?;
            match key.to_string().as_str() {
                "bits" => {
                    let array: ExprArray = input.parse()?;
                    for element in array.elems.iter() {
                        let Expr::Lit(ExprLit { lit: Lit::Int(value), .. }) = element else {
                            return Err(syn::Error::new_spanned(element, "expected an integer bit index"));
                        };
                        let bit: u32 = value.base10_parse()?;
                        if bit >= 64 {
                            return Err(syn::Error::new_spanned(value, "bit index must be below 64"));
                        }
                        bits.push(bit);
                    }
                }
                "mask" => {
                    let value: LitInt = input.parse()?;
                    mask = value.base10_parse::<u64>()?;
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        key,
                        format!("unknown `pullback_sieve` argument `{other}`"),
                    ));
                }
            }
            if input.is_empty() {
                break;
            }
            let _comma: token::Comma = input.parse()?;
        }
        for &bit in &bits {
            mask |= 1u64 << bit;
        }
        Ok(Self { bits, mask })
    }
}

/// Expand `#[pullback_sieve(...)]` on a function.
pub(crate) fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as SieveArgs);
    let function = parse_macro_input!(item as ItemFn);
    let function_name = function.sig.ident.clone();
    let module = format_ident!("{}_pullback_sieve", function_name);
    let count = args.bits.len();
    let bits = args.bits.clone();
    let mask = args.mask;
    let count_check = if count > 0 {
        quote! { const _: () = assert!(BIT_COUNT > 0usize); }
    } else {
        quote! {}
    };

    quote! {
        #function

        #[allow(non_snake_case)]
        pub mod #module {
            /// Number of wired incidence bits.
            pub const BIT_COUNT: usize = #count;
            /// Wired bit indices in argument order.
            pub const BITS: [u32; #count] = [#(#bits),*];
            /// The compile-time incidence mask.
            pub const INCIDENCE_MASK: u64 = #mask;

            /// Restrict an external mask to the wired incidence bits.
            pub fn wire(mask: u64) -> u64 {
                mask & INCIDENCE_MASK
            }

            /// Intersect two incidence words and keep the wired bits.
            pub fn sieve(left: u64, right: u64) -> u64 {
                left & right & INCIDENCE_MASK
            }

            /// True when bit `index` is set in `bits`.
            pub fn has(bits: u64, index: u32) -> bool {
                index < 64u32 && ((bits >> index) & 1u64) == 1u64
            }

            /// Number of wired bits present in `bits`.
            pub fn selected_count(bits: u64) -> u32 {
                (bits & INCIDENCE_MASK).count_ones()
            }

            #count_check
        }
    }
    .into()
}
