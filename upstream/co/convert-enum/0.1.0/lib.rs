use convert_enum::{From, TryInto};

#[derive(From, TryInto)]
pub enum Message {
    Text(String),
    Count(u32),
    #[convert_enum(optout)]
    End,
}

pub fn extract(message: Message) -> Result<String, Message> {
    String::try_from(message)
}
