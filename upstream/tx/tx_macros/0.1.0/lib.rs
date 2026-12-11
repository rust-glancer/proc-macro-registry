use tx_error::{AppErrCode, CodeMsg};

pub enum Other {
    Business(AppErrCode),
}

#[derive(Debug, Copy, Clone, CodeMsg)]
#[err(domain = "SYS")]
#[ie(Other)]
pub enum Error {
    #[err("short")]
    A,
    #[err(12, "long")]
    B,
    #[err(msg = "named", code = 13)]
    C,
}

pub fn code() -> AppErrCode {
    Error::B.err_code()
}

pub fn convert() -> Other {
    Error::C.into()
}
