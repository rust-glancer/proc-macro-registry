use elvis_core_support::{EnumStyle, Setter};

#[derive(Default, Setter)]
pub struct Style {
    pub color: String,
    pub opacity: Option<u8>,
    #[skip]
    pub inner: u8,
}

#[derive(EnumStyle)]
pub enum Display {
    InlineBlock,
    Grid,
}

pub fn default_style() -> Style {
    Style::new().color("red").opacity(50u8)
}
