use wezterm_dynamic::{FromDynamic, ToDynamic};

#[derive(Default, ToDynamic, FromDynamic)]
pub struct Point {
    #[dynamic(rename = "X")]
    pub x: u32,
    #[dynamic(skip)]
    pub cache: u32,
}

#[derive(ToDynamic, FromDynamic)]
pub enum Mode {
    Dark,
    Light,
}

#[derive(ToDynamic, FromDynamic)]
pub enum Change {
    Reset,
    Indexed(u8),
    Rgb { red: u8, green: u8, blue: u8 },
}

#[derive(ToDynamic, FromDynamic)]
pub struct Wrapper<T: ToDynamic = Point> {
    pub item: T,
}

#[derive(ToDynamic, FromDynamic)]
#[dynamic(into = "String", try_from = "String")]
pub struct Modifiers {
    pub bits: u16,
}

impl From<&Modifiers> for String {
    fn from(value: &Modifiers) -> Self {
        value.bits.to_string()
    }
}

impl TryFrom<String> for Modifiers {
    type Error = std::num::ParseIntError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Self {
            bits: value.parse()?,
        })
    }
}

pub fn names() -> (&'static [&'static str], &'static [&'static str]) {
    (Change::variants(), Wrapper::<Point>::possible_field_names())
}
