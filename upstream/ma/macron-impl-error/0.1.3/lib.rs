use macron::{Display, Error};

#[derive(Debug, Display, Error)]
pub enum Failure {
    Tuple(u32, #[source] Box<std::io::Error>),
    Named { source: Option<Box<std::io::Error>> },
    Unit,
}

pub fn source(error: &Failure) -> Option<&(dyn std::error::Error + 'static)> {
    std::error::Error::source(error)
}
