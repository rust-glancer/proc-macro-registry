use topcoat::view::{Props, StaticClass, attributes, class};

#[derive(Props)]
pub struct PanelProps {
    #[default("Save".into())]
    #[into]
    pub title: String,
    #[default]
    pub disabled: bool,
}

pub const BUTTON: StaticClass = class!("button");

pub fn check() -> PanelProps {
    PanelProps::builder().title("Cancel").build()
}

pub fn check_attributes(cx: &topcoat::context::Cx, key: &str, value: &str) {
    let _ = attributes!((key) = (value));
}
