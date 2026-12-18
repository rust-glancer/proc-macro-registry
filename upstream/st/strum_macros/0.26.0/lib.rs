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
    let iter = colors();
    assert_eq!(iter.clone().len(), 2);
    assert!(matches!(iter.clone().next_back(), Some(Color::Blue)));
    assert_eq!(Color::COUNT, 2);
    let _ = format!("{iter:?}");
    fn fused(_: impl std::iter::FusedIterator<Item = Color>) {}
    fused(iter);
}
