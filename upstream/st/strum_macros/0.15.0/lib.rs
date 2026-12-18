use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(EnumIter)]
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
    let iter = colors();
    assert_eq!(iter.clone().len(), 2);
}

#[cfg(feature = "check-negative")]
pub fn cannot_reverse() {
    let _ = colors().next_back(); // expected-error E0599
}

#[derive(strum_macros::Display, strum_macros::AsRefStr, strum_macros::IntoStaticStr)]
pub enum Status {
    #[strum(serialize = "active")]
    Active,
    Busy,
}

pub fn label(status: Status) -> String {
    let _: &str = status.as_ref();
    let _: &'static str = (&status).into();
    let text = status.to_string();
    let _: &'static str = status.into();
    text
}
