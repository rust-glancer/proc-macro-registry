use pi_result::prelude::ThisError;

#[derive(Debug, ThisError)]
#[pi_result(crate = ::pi_result)]
pub enum Invalid {
    #[error("invalid request {0}")]
    Request(u32),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub fn describe(error: std::io::Error) -> String {
    Invalid::from(error).to_string()
}
