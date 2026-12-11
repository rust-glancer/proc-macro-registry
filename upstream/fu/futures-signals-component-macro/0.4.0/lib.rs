use futures_signals_component_macro::component;

#[component(render_fn = render)]
pub struct Button {
    #[default(String::new())]
    title: String,
    #[signal]
    disabled: bool,
}

fn render(props: ButtonProps) -> ButtonProps {
    props
}

pub fn sample() -> ButtonProps {
    render(ButtonProps::new().title("Open".into()).disabled(false))
}
