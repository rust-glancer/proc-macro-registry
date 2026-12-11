use kg_display_derive::Display;

#[derive(Display)]
#[display(fmt = "value {message}")]
pub struct ResultValue {
    pub message: String,
}

#[derive(Display)]
pub enum Response {
    #[display("{a0}:{a2}")]
    Result(String, u8, u8),
    #[display(fmt = "none", alt = "no response")]
    Empty,
}

pub fn describe(value: &Response) -> String {
    format!("{:#}", value)
}
