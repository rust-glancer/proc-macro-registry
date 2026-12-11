#[derive(Debug, tightbeam_derive::Errorizable)]
pub enum Failure {
    #[error("timed out")]
    Timeout,
    #[error("missing")]
    Missing,
}

#[repr(u8)]
#[derive(Clone, Copy, tightbeam_derive::Flaggable)]
pub enum Mode {
    Read = 1,
    Write = 2,
}
