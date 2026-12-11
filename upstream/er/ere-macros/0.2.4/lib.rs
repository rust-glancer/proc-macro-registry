#[ere::regex("^([a-z]+)$")]
pub struct Word<'a>(pub &'a str);
