use ratatui_kit::{
    AnyElement, Props, component,
    components::{Route, Text},
    element, routes, with_layout_style,
};

#[with_layout_style(width, gap)]
#[derive(Default, Props)]
pub struct BannerProps {
    pub text: String,
}

#[component]
pub fn Banner(props: &BannerProps) -> impl Into<AnyElement<'static>> {
    element!(Text(text: props.text.clone()))
}

pub fn route_table() -> Vec<Route> {
    routes!("/" => Banner(text: "Ready".into()))
}
