use thiserrorctx::{Context, context_error};

#[context_error(result = "Reading")]
pub enum ReadError {
    #[error("invalid input")]
    Invalid,
}

#[context_error]
pub enum LoadError {
    #[error("could not load {0}")]
    Load(String),
}

pub fn read() -> Reading<()> {
    Err(ReadError::Invalid).context("read command")
}

pub fn load() -> LoadResult<()> {
    Err(LoadError::Load("file".into()).context("load command"))
}
