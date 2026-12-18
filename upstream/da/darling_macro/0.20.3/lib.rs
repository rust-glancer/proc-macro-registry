use darling::export::syn;
use darling::{FromAttributes, FromDeriveInput, FromField, FromMeta, FromTypeParam, FromVariant};

fn read_label(meta: &syn::Meta) -> darling::Result<String> {
    String::from_meta(meta)
}

#[derive(FromMeta)]
pub struct Options {
    #[darling(rename = "name", with = "read_label")]
    pub label: String,
}

#[derive(FromDeriveInput)]
#[darling(attributes(settings))]
pub struct Input {
    pub enabled: bool,
}

#[derive(FromField)]
#[darling(attributes(settings))]
pub struct FieldOptions {
    pub enabled: bool,
}

#[derive(FromVariant)]
#[darling(attributes(settings))]
pub struct VariantOptions {
    pub enabled: bool,
}

#[derive(FromTypeParam)]
#[darling(attributes(settings))]
pub struct TypeOptions {
    pub enabled: bool,
}

#[derive(FromAttributes)]
#[darling(attributes(settings))]
pub struct Extra {
    pub enabled: bool,
}

pub fn field(item: &syn::Field) -> darling::Result<FieldOptions> {
    FieldOptions::from_field(item)
}

pub fn input(item: &syn::DeriveInput) -> darling::Result<Input> {
    Input::from_derive_input(item)
}
