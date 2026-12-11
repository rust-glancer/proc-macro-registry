use try_from_expr::TryFromExpr;

#[derive(TryFromExpr)]
pub enum Mode {
    Read,
    Write,
}

pub fn check() -> syn::Result<Mode> {
    Mode::try_from(&syn::parse_quote!(Mode::Read))
}
