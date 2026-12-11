extern crate conrod_core;

pub use conrod_core::{widget, Theme};

#[derive(conrod_core::WidgetCommon)]
pub struct Button {
    #[conrod(common_builder)]
    pub builder: widget::CommonBuilder,
}

#[derive(conrod_core::WidgetCommon_)]
pub struct InternalButton {
    #[conrod(common_builder)]
    pub builder: widget::CommonBuilder,
}

#[derive(Clone, conrod_core::WidgetStyle)]
pub struct Style {
    #[conrod(default = "12")]
    pub width: Option<u32>,
}

#[derive(Clone, conrod_core::WidgetStyle_)]
pub struct InternalStyle {
    #[conrod(default = "12")]
    pub width: Option<u32>,
}
