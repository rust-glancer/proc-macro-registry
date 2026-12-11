#[derive(easy_from::EasyFrom)]
pub enum Failure<'a> {
    Read(#[from] &'a str),
    Hidden(String),
}
