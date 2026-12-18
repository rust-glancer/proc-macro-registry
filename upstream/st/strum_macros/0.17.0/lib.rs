use strum::{EnumIter, IntoEnumIterator};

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
    assert!(matches!(iter.clone().next_back(), Some(Color::Blue)));
}
