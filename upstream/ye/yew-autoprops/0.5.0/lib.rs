use yew::{Html, component, html};
use yew_autoprops::autoprops;

#[autoprops]
#[component(Label)]
pub fn label(title: &String) -> Html {
    html! { <span>{title.as_str()}</span> }
}

pub fn props() -> LabelProps {
    LabelProps {
        title: "Label".into(),
    }
}
