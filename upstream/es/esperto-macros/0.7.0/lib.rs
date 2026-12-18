use esperto::types::Scalar;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Scalar)]
pub enum Button {
    Start,
    Menu,
    Escape,
}

pub fn ordinal(button: Button) -> usize {
    button.index()
}
