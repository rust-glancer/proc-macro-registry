use quick_impl::{quick_impl, quick_impl_all};

#[quick_impl(pub const new)]
pub struct Label {
    #[quick_impl(pub get)]
    #[quick_impl(pub with)]
    text: &'static str,
}

#[quick_impl_all(pub get)]
pub struct Position {
    x: i32,
    y: i32,
}

pub fn value() -> Label {
    Label::new("first").with_text("second")
}
