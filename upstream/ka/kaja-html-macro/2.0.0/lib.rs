pub fn status(value: &str) -> String {
    kaja_html_macro::html! {{ <p>$value</p> }}
}
