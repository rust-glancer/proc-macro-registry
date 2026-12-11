use sea_bae::FromAttributes;

#[derive(FromAttributes)]
pub struct Options {
    pub name: syn::LitStr,
    pub flag: Option<()>,
}

pub fn parse(input: &[syn::Attribute]) -> syn::Result<Option<Options>> {
    Options::try_from_attributes(input)
}
