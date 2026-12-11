use plait::{ToHtml, component, html};

component! {
    pub fn Label(text: String) { span { (text) } }
}

pub fn render(text: String) -> String {
    html! { @Label(text: text) {} }.to_html()
}

pub fn heading(text: &str) -> String {
    html! { h1 { (text) } }.to_html()
}
