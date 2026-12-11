use rstml_to_string_macro::html;

pub fn greeting(name: &str) -> String {
    html!(<div>"Hello "{name}</div>)
}
