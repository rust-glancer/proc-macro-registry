use better_bae::{FromAttributes, TryFromAttributes};

#[derive(FromAttributes)]
#[bae("choice")]
pub struct Picker {
    pub label: syn::LitStr,
}

pub fn pick(attributes: &[syn::Attribute]) -> syn::Result<Option<Picker>> {
    Picker::try_from_attributes(attributes)
}
