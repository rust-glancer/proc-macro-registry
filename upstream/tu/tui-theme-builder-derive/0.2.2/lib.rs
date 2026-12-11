use ratatui::{
    style::{Color, Style},
    widgets::BorderType,
};
use tui_theme_builder::ThemeBuilder;

pub struct Palette {
    fg: Color,
    enabled: bool,
}

#[derive(ThemeBuilder)]
#[builder(context = Palette)]
pub struct Theme {
    #[style(fg = fg, bold)]
    style: Style,
    #[border_type(Rounded)]
    border: BorderType,
    #[builder(value = enabled)]
    enabled: bool,
    #[builder(value = default)]
    count: u32,
}
