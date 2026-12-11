use error_rules::Error;

#[derive(Debug, Error)]
#[error_prefix = "App"]
pub enum Fault {
    #[error_from("io: {}", 0)]
    Io(std::io::Error),
    #[error_kind("missing")]
    Missing,
    #[error_kind("message {} code {}", 1, 0)]
    Details(u16, String),
}

pub fn wrap(source: std::io::Error) -> (String, std::io::Error) {
    let error = Fault::from(source);
    (error.to_string(), error.into())
}
