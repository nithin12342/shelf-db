// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
// Stage 2 Agent D, node D1. Derive(SheafStalk).
//
// The derive never edits the input struct. A derive macro can only add items.
// It emits a 64-byte aligned wrapper and a structure-of-arrays layout module.
// Every offset is a const expression, so the compiler checks the layout.

use proc_macro::TokenStream;
use proc_macro2::Ident;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Data, DeriveInput, Fields, Type};

/// Expand `#[derive(SheafStalk)]` on a named-field struct.
pub(crate) fn expand(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let name = input.ident.clone();

    if !input.generics.params.is_empty() {
        return syn::Error::new_spanned(&name, "SheafStalk does not support generics")
            .to_compile_error()
            .into();
    }

    let named = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => fields,
            _ => {
                return syn::Error::new_spanned(&name, "SheafStalk needs named fields")
                    .to_compile_error()
                    .into()
            }
        },
        _ => {
            return syn::Error::new_spanned(&name, "SheafStalk applies to structs only")
                .to_compile_error()
                .into()
        }
    };

    let idents: Vec<Ident> = named.named.iter().map(|f| f.ident.clone().unwrap()).collect();
    let types: Vec<Type> = named.named.iter().map(|f| f.ty.clone()).collect();
    let labels: Vec<String> = idents.iter().map(|i| i.to_string()).collect();
    let count = idents.len();

    let module = format_ident!("{}_sheaf_stalk", snake_case(&name.to_string()));
    let wrapper = format_ident!("{}Aligned64", name);

    // One const assertion per field. The offset table is built by a const
    // function below, which rounds the cursor up before each field.
    let size_checks: Vec<proc_macro2::TokenStream> = (0..count)
        .map(|i| {
            quote! {
                const _: () = assert!(
                    OFFSETS[#i] + SIZES[#i] <= STRUCT_SIZE,
                    "field layout exceeds the struct size"
                );
            }
        })
        .collect();

    quote! {
        impl #name {
            /// Compile-time alignment required by the native 64-byte ABI.
            pub const SHEAF_ALIGN: usize = 64usize;
            /// Number of fields in the structure-of-arrays layout.
            pub const SHEAF_FIELD_COUNT: usize = #count;
            /// Byte offset of one field inside the C-shaped record.
            pub const fn sheaf_field_offset(index: usize) -> usize {
                #module::OFFSETS[index]
            }
            /// True when the emitted wrapper keeps the ABI alignment.
            pub const fn sheaf_alignment_is_valid() -> bool {
                ::std::mem::align_of::<#wrapper>() == 64usize
            }
        }

        #[doc = "64-byte aligned wrapper that carries a `SheafStalk` record."]
        #[repr(C, align(64))]
        pub struct #wrapper {
            pub value: #name,
        }

        #[allow(non_snake_case)]
        pub mod #module {
            /// The required alignment, in bytes.
            pub const ALIGNMENT: usize = 64usize;
            /// Field names in declaration order.
            pub const NAMES: [&str; #count] = [#(#labels),*];
            /// Size of each field, in bytes.
            pub const SIZES: [usize; #count] = [#(::std::mem::size_of::<#types>()),*];
            /// Alignment of each field, in bytes.
            pub const ALIGNS: [usize; #count] = [#(::std::mem::align_of::<#types>()),*];
            /// Stride of each SoA array: one field per array.
            pub const SOA_STRIDES: [usize; #count] = SIZES;
            /// Size of the source record.
            pub const STRUCT_SIZE: usize = ::std::mem::size_of::<super::#name>();
            /// Byte offset of each field in the real in-memory record.
            ///
            /// `offset_of!` is rustc's own layout result. It stays correct
            /// when a `repr(Rust)` struct reorders fields.
            pub const OFFSETS: [usize; #count] = [
                #(::std::mem::offset_of!(super::#name, #idents)),*
            ];

            /// Byte offset of field `index`.
            pub const fn field_offset(index: usize) -> usize {
                OFFSETS[index]
            }

            /// True when every field stays inside the record.
            pub const fn layout_is_valid() -> bool {
                let mut index = 0usize;
                while index < #count {
                    if OFFSETS[index] + SIZES[index] > STRUCT_SIZE {
                        return false;
                    }
                    index += 1;
                }
                true
            }

            const _: () = assert!(::std::mem::size_of::<super::#wrapper>() % 64usize == 0);
            const _: () = assert!(::std::mem::align_of::<super::#wrapper>() == 64usize);
            #(#size_checks)*
        }
    }
    .into()
}

/// Convert a CamelCase identifier to snake_case for the generated module name.
fn snake_case(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 4);
    for (index, ch) in value.chars().enumerate() {
        if ch.is_uppercase() && index > 0 {
            out.push('_');
        }
        out.extend(ch.to_lowercase());
    }
    out
}
