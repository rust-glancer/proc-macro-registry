use rust_alert::alert;

#[alert(errors = [std::io::Error, std::num::ParseIntError])]
pub struct Failure;

pub fn load(text: Result<&str, std::io::Error>) -> Result<u32, Failure> {
    Ok(text?.parse()?)
}
