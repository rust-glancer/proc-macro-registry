use macron::From;

#[derive(From)]
#[from(&str, expr = value.to_string())]
pub struct Text(String);

#[derive(From)]
pub enum Message {
    #[from(&str, with = String::from)]
    Text(String),
    Io(Box<std::io::Error>),
    #[from(skip)]
    Other(u8),
}

pub fn convert(error: std::io::Error, input: &str) -> (Text, Message, Message) {
    (Text::from(input), Message::from(input), error.into())
}
