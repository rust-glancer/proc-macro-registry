use tailwind_fuse::*;

#[derive(TwVariant)]
#[tw(class = "rounded")]
pub enum Size {
    #[tw(default, class = "px-2")]
    Small,
    #[tw(class = "px-4")]
    Large,
}

#[derive(TwClass)]
#[tw(class = "inline-flex")]
pub struct Button {
    pub size: Size,
}

pub fn classes() -> String {
    Button::builder().size(Size::Large).to_class()
}
