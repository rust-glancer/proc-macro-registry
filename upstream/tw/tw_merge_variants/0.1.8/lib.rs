use tw_merge::{
    AsTailwindClass, IntoBuilder, IntoTailwindClass, TailwindMerge, TwClass, TwVariant,
};

#[derive(TwVariant)]
#[tw(class = "block")]
pub enum Size {
    #[tw(default, class = "h-8")]
    Small,
    #[tw(class = "h-12")]
    Large,
}

#[derive(TwClass)]
#[tw(class = "flex")]
pub struct Button {
    size: Size,
}

pub fn button() -> Button {
    Button::builder().size(Size::Large).build()
}

pub fn classes(button: &Button) -> String {
    button.to_class()
}
