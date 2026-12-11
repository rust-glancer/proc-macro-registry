use webio_macros::{html, replace, webio_main};

pub fn text(name: &str) -> String {
    replace!("Hello, {{name}}", name = name)
}

pub fn markup(name: &str) -> String {
    html!("<p>{{name}}</p>", name = name)
}

#[webio_main]
async fn start() {
    let _ = markup("WebIO");
}
