use stylist::{GlobalStyle, Style, StyleSource};
use yew::{function_component, html, Html};

pub fn sheet() -> stylist::ast::Sheet {
    stylist::ast::sheet!("color: red;")
}

pub fn source(color: &str) -> StyleSource {
    stylist::css!("color: ${color};", color = color)
}

pub fn style() -> stylist::Result<Style> {
    stylist::style!("color: blue;")
}

pub fn global() -> stylist::Result<GlobalStyle> {
    stylist::global_style!("body { color: green; }")
}

#[stylist::yew::styled_component(Paint)]
pub fn paint() -> Html {
    html! { <div class={css!("color: green;")}/> }
}

#[stylist::yew::styled_component_impl]
#[function_component(Render)]
pub fn render() -> Html {
    let _: Style = stylist::yew::use_style!("color: red;");
    html! { <div class={css!("color: blue;")}/> }
}

pub fn spacing() -> StyleSource {
    stylist::css! { margin: 0 12px 4px; color: blue; }
}
