extern crate derive_error_chain;
extern crate error_chain;

use derive_error_chain::ErrorChain;

#[derive(Debug, ErrorChain)]
#[error_chain(backtrace = false)]
pub enum FailureKind {
    Msg(String),
    #[error_chain(foreign)]
    Io(std::io::Error),
    #[error_chain(custom)]
    Missing,
}

pub fn parse(value: Option<u32>) -> Result<u32> {
    value.chain_err(|| FailureKind::Missing)
}
