#[macro_use]
extern crate display_derive;

#[derive(Display)]
#[display(fmt = "code: {}", code)]
pub struct Code {
    pub code: u32,
}

#[derive(Display)]
pub enum Failure {
    #[display(fmt = "message: {}", _0)]
    Message(String),
    #[display(fmt = "empty")]
    Empty,
}

pub fn describe(error: Failure) -> String {
    error.to_string()
}
