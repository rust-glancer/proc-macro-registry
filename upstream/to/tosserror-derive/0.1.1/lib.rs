use tosserror_derive::Toss;

#[derive(Toss)]
#[visibility(pub)]
pub struct ReadError {
    pub message: String,
    pub source: std::io::Error,
}

#[derive(Toss)]
#[visibility(pub)]
pub enum ReportError {
    #[visibility(pub(crate))]
    Parse {
        #[source]
        error: std::num::ParseIntError,
    },
    Code(#[from] std::io::Error),
    Missing,
}

pub fn read() -> Result<u32, ReadError> {
    Ok::<u32, std::io::Error>(1).toss_read_with(|| "read".into())
}

pub fn parse() -> Result<u32, ReportError> {
    "1".parse().toss_parse()
}
