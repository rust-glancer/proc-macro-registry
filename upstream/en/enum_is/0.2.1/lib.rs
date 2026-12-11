use enum_is::EnumIs;

#[derive(EnumIs)]
pub enum Entry {
    #[enum_is(rename = "is_present")]
    Ready,
    Missing,
}

#[derive(EnumIs)]
pub enum Message {
    #[enum_is(rename = "has_body")]
    Body(String),
    #[enum_is(rename = "has_code")]
    Code { value: u16 },
    #[enum_is(ignore)]
    Hidden,
}

pub fn has_value(message: &Message) -> bool {
    message.has_body() || message.has_code()
}
