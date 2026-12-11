#[enumber::convert]
#[repr(u16)]
pub enum Reply {
    Accepted = 1,
    Pending = 7,
}

#[derive(enumber::Convert)]
#[repr(u8)]
pub enum Status {
    #[value(2)]
    Open,
    #[value(4)]
    Closed,
}

#[enumber::into]
#[repr(u16)]
pub enum Message {
    Ready = 1,
    #[value(2)]
    Deferred(String),
}

#[derive(enumber::Into)]
#[repr(u16)]
pub enum Problem {
    #[value(1)]
    Missing,
    #[value(5)]
    Invalid(String),
}

pub fn reply(text: &str) -> Result<u16, ParseReplyError> {
    Ok(text.parse::<Reply>()?.into())
}

#[derive(enumber::Convert)]
pub enum OpenCode {
    #[value(1)]
    Accepted,
    #[default]
    Unknown(u16),
}

pub fn code(value: u16) -> OpenCode {
    value.into()
}
