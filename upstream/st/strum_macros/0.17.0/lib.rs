use strum::{EnumCount, EnumIter, IntoEnumIterator};

#[derive(EnumCount, EnumIter)]
pub enum Color {
    Red,
    #[strum(disabled)]
    Hidden,
    Blue,
}

pub fn colors() -> ColorIter {
    Color::iter()
}

pub fn check() {
    assert_eq!(Color::COUNT, 3);
    let iter = colors();
    assert_eq!(iter.clone().len(), 2);
    assert!(matches!(iter.clone().next_back(), Some(Color::Blue)));
}

#[derive(
    strum::FromRepr, strum::Display, strum::AsRefStr, strum::IntoStaticStr, strum::EnumVariantNames,
)]
#[repr(u16)]
#[strum(serialize_all = "snake_case")]
pub enum Level {
    Low = 2,
    #[strum(serialize = "high")]
    High,
}

#[derive(strum::EnumString)]
pub enum Entry {
    Start,
    #[strum(default)]
    Unknown(String),
}

pub const LOW: Option<Level> = Level::from_repr(2);

pub fn strings(level: Level) {
    let _: &str = level.as_ref();
    let _: &'static str = (&level).into();
    let _: String = level.to_string();
    let _: &'static str = level.into();
    let _: &'static [&'static str] = <Level as strum::VariantNames>::VARIANTS;
    let entry = Entry::try_from("other");
    let _: Result<Entry, strum::ParseError> = entry;
    let _: Result<Entry, strum::ParseError> = "Start".parse();
}
