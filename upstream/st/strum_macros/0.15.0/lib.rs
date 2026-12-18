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
