use rscx::{component, html, html_ide, props};

#[props]
pub struct StandaloneProps {
    #[builder(default)]
    title: String,
}

#[component]
pub fn Section(#[builder(default)] title: String, children: String) -> String {
    title + &children
}

#[component]
pub fn Empty() -> String {
    String::new()
}

pub fn nested(value: &str) -> String {
    html! { <div><span>{value}</span></div> }
}

pub fn ide(value: &str) -> String {
    html_ide! { <div>{value}</div> }
}
