#[derive(deluxe::ParseAttributes, deluxe_macros::ExtractAttributes, deluxe::ParseMetaItem)]
#[deluxe(attributes(settings))]
pub struct Settings {
    #[deluxe(default = default_limit())]
    pub limit: u16,
}

fn default_limit() -> u16 {
    10
}

pub fn parse(input: &syn::DeriveInput) -> deluxe::Result<Settings> {
    deluxe::parse_attributes(input)
}

pub fn extract(input: &mut syn::DeriveInput) -> deluxe::Result<Settings> {
    deluxe::extract_attributes(input)
}

pub fn field(input: syn::parse::ParseStream<'_>) -> deluxe::Result<Settings> {
    <Settings as deluxe::ParseMetaItem>::parse_meta_item(input, deluxe::ParseMode::Unnamed)
}
