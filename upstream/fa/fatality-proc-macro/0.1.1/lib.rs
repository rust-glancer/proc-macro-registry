use fatality::{fatality, Fatality, Split};

#[fatality(splitable)]
pub enum Message {
    #[error("a warning")]
    Warning,
    #[fatal]
    #[error("failed")]
    Failure,
}

#[fatality]
pub enum Error {
    #[fatal(false)]
    #[error("retry after {0}")]
    Retry(u32),
    #[fatal(true)]
    #[error("permanent")]
    Permanent,
}

pub fn classification(error: &Error) -> bool {
    error.is_fatal()
}

pub fn split(message: Message) -> Result<JfyiMessage, FatalMessage> {
    message.split()
}

#[fatality]
#[fatal(forward)]
#[error(transparent)]
pub struct Wrapper(Error);

pub fn forwarded(wrapper: &Wrapper) -> bool {
    wrapper.is_fatal()
}
