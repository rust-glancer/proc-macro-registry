#[derive(bae2::FromAttributes)]
pub struct Options {
    pub rename: Option<syn::LitStr>,
}
