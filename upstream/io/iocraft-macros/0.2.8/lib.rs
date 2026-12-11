use iocraft::prelude::{component, element, AnyElement, Props, View};

#[derive(Default, Props)]
pub struct MessageProps {
    pub message: String,
}

#[component]
pub fn Message(props: &MessageProps) -> AnyElement<'static> {
    let _message = &props.message;
    element!(View).into()
}

pub fn example() -> AnyElement<'static> {
    element!(Message(key: "message")).into()
}
