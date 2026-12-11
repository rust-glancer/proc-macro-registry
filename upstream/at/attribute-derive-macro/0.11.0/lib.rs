use attribute_derive::FromAttr;

const DEFAULT_LIMIT: u32 = 16;

#[derive(FromAttr)]
#[from_attr(ident = run, aliases = [execute, task])]
pub struct Args {
    #[attribute(default = DEFAULT_LIMIT)]
    pub limit: u32,
    #[attr(optional)]
    pub label: Option<String>,
}

#[allow(deprecated)]
#[derive(attribute_derive::Attribute)]
struct Count(u32);

pub fn read(args: &[syn::Attribute]) -> syn::Result<Args> {
    Args::from_attributes(args)
}

pub fn count(attr: &syn::Attribute) -> syn::Result<u32> {
    Count::from_attribute(attr).map(|value| value.0)
}

pub const ARGUMENT_NAMES: &[&str] = <Args as attribute_derive::AttributeIdent>::IDENTS;
