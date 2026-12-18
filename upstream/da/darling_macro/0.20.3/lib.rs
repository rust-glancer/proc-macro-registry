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

fn normalize(name: String) -> String {
    name.to_uppercase()
}

#[derive(FromField)]
#[darling(attributes(settings))]
pub struct FieldOptions {
    #[darling(map = "normalize")]
    pub name: String,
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

#[derive(FromMeta)]
pub enum Mode {
    Default,
    Value(String),
}

#[derive(FromMeta)]
pub struct Enabled;

#[derive(FromMeta)]
pub struct Label(pub String);

pub fn parse_mode(value: &str) -> darling::Result<Mode> {
    Mode::from_string(value)
}

#[test]
fn parse_flags_and_values() {
    Enabled::from_word().unwrap();
    let label = Label::from_meta(&syn::parse_quote!(name = "example")).unwrap();
    assert_eq!(label.0, "example");
    assert!(matches!(parse_mode("default"), Ok(Mode::Default)));
}
