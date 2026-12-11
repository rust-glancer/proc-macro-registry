use enum_kinds::EnumKind;

#[derive(EnumKind)]
#[enum_kind(MessageKind, derive(Hash), doc = "The category of a message.")]
pub enum Message<'a, T>
where
    T: Copy,
{
    Ready,
    Text(&'a str),
    Value { data: T },
}

pub fn kinds(message: Message<'_, u8>) -> (MessageKind, MessageKind) {
    let borrowed = MessageKind::from(&message);
    (borrowed, message.into())
}
