use thaw_macro::WriteCSSVars;

#[derive(WriteCSSVars)]
pub struct Theme {
    text_color: String,
    body_size: u32,
}

pub fn variables(theme: &Theme) -> String {
    let mut out = String::new();
    theme.write_css_vars(&mut out);
    out
}
