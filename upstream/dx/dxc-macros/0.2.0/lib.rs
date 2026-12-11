#[derive(dxc_macros::PropsDefault)]
pub struct Props {
    pub active: Option<bool>,
    #[props_default(value = "button")]
    pub label: Option<String>,
    #[props_default(skip)]
    pub hidden: Option<String>,
}

pub fn classes() -> String {
    dxc_macros::classes!("base", true, "selected")
}

mod panel {
    use dioxus::prelude::*;

    dxc_macros::props!(
        Panel {
            label: String,
            pressed: bool,
        },
        derive(Eq)
    );
}

pub fn panel_defaults() -> panel::Panel {
    panel::Panel::default()
}
