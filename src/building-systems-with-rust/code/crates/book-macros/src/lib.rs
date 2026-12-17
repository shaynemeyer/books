//! Chapter 26 procedural macro crate (`proc-macro = true`).
//!
//! Demonstrates all three procedural macro flavors:
//! - Derive macro: `#[derive(FieldNames)]` with `#[field_name(skip)]`
//! - Attribute macro: `#[audit_tag("...")]`
//! - Function-like macro: `make_status_codes!(NAME = value, ...)`

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Data, DeriveInput, Fields, Ident, ItemFn, LitInt, LitStr, Token, parse_macro_input};

/// Generates `pub const FIELD_NAMES: &'static [&'static str]` for structs with named fields.
///
/// Fields marked `#[field_name(skip)]` are omitted. Emits a spanned compile error on enums
/// or tuple structs.
#[proc_macro_derive(FieldNames, attributes(field_name))]
pub fn derive_field_names(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_field_names(&input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn expand_field_names(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let struct_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let Data::Struct(data_struct) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "FieldNames can only be derived for structs with named fields",
        ));
    };

    let Fields::Named(fields_named) = &data_struct.fields else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "FieldNames requires a struct with named fields",
        ));
    };

    let mut names = Vec::new();
    for field in &fields_named.named {
        let mut skipped = false;
        for attr in &field.attrs {
            if attr.path().is_ident("field_name") {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("skip") {
                        skipped = true;
                        Ok(())
                    } else {
                        Err(meta.error("expected `skip` inside #[field_name(...)]"))
                    }
                })?;
            }
        }
        if !skipped && let Some(ident) = &field.ident {
            names.push(ident.to_string());
        }
    }

    Ok(quote! {
        impl #impl_generics #struct_name #ty_generics #where_clause {
            pub const FIELD_NAMES: &'static [&'static str] = &[#( #names ),*];
        }
    })
}

/// Attribute macro that preserves a function and emits a companion `<FN_UPPER>_AUDIT_TAG` constant.
#[proc_macro_attribute]
pub fn audit_tag(attr: TokenStream, item: TokenStream) -> TokenStream {
    let tag = parse_macro_input!(attr as LitStr);
    let func = parse_macro_input!(item as ItemFn);

    let const_ident = format_ident!("{}_AUDIT_TAG", func.sig.ident.to_string().to_uppercase());
    let vis = &func.vis;

    quote! {
        #vis const #const_ident: &str = #tag;
        #func
    }
    .into()
}

struct StatusEntry {
    name: Ident,
    _eq: Token![=],
    value: LitInt,
}

impl Parse for StatusEntry {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Ok(Self {
            name: input.parse()?,
            _eq: input.parse()?,
            value: input.parse()?,
        })
    }
}

struct StatusTable {
    entries: Punctuated<StatusEntry, Token![,]>,
}

impl Parse for StatusTable {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Ok(Self {
            entries: Punctuated::parse_terminated(input)?,
        })
    }
}

/// Function-like procedural macro turning `NAME = code` entries into `pub const NAME: i32 = code;`.
#[proc_macro]
pub fn make_status_codes(input: TokenStream) -> TokenStream {
    let table = parse_macro_input!(input as StatusTable);
    let defs = table.entries.iter().map(|entry| {
        let name = &entry.name;
        let value = &entry.value;
        quote! { pub const #name: i32 = #value; }
    });

    quote! { #( #defs )* }.into()
}
