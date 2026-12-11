use from_attr::__internal::syn;
use from_attr::FromAttr;

#[derive(from_attr::FromIdent)]
pub enum Stage {
    Startup,
    Shutdown,
}

const RETRIES: u32 = 3;

#[derive(FromAttr)]
#[attribute(idents = [config, old_config])]
pub struct Options {
    #[attribute(rename = "retry", default = RETRIES)]
    pub retries: u32,
    pub tracing: bool,
    pub stage: Stage,
}

#[derive(FromAttr)]
#[attribute(idents = [marker])]
pub struct Marker;

pub fn parse(attrs: &[syn::Attribute]) -> syn::Result<Option<Options>> {
    Ok(Options::from_attributes(attrs)?.map(|value| value.value))
}
