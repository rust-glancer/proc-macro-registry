use ayyeve_piston_ui::prelude::{Dropdownable, ScrollableItemGettersSetters, Vector2};

#[derive(Clone, Debug, ayyeve_ui_proc_macros::Dropdown)]
pub enum Mode {
    #[Dropdown(display = "Manual control")]
    Manual,
    Standard,
    #[Dropdown(ignore)]
    Hidden,
}

#[derive(ayyeve_ui_proc_macros::ScrollableGettersSetters)]
#[Scrollable(selectable = false, multi_selectable = true)]
pub struct Entry {
    size: Vector2,
    tag: String,
}

pub fn names() -> Vec<String> {
    Mode::variants()
        .into_iter()
        .map(|mode| mode.display_text())
        .collect()
}
