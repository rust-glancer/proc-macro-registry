use prest_html_macro::html;

pub fn message(name: &str) -> prest::PreEscaped<String> {
    html! { p { (name) } }
}
