use ink_rs::{Element, Props, Scope, Text, rsx};

#[derive(Default, PartialEq, Props)]
#[props(component = render_title)]
pub struct Title {
    #[props(into)]
    pub title: String,
}

fn render_title(_: &mut Scope, props: &Title) -> Element {
    Text::new(&props.title).into()
}

pub fn greeting() -> Element {
    rsx! { Text { "hello" } }.into()
}
