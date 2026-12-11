pub fn message(name: &str) -> String {
    html_to_string_macro::html!(<p>"Hello "{name}</p>)
}

pub fn styled_message(class: &str, name: &str) -> String {
    html_to_string_macro::html!(<span class={class}>{name}</span>)
}
