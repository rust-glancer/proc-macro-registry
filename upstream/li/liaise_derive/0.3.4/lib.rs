use liaise::{ErrorRegistry, Liaise, LiaiseCodes, RegisterErrors};

#[derive(RegisterErrors)]
#[error_prefix("STORAGE")]
pub enum StorageCodes {
    Missing = 1,
    Invalid = 2,
}

#[derive(Debug, LiaiseCodes)]
#[liaise(prefix = "DEV", domain = "storage")]
pub enum Fault {
    #[liaise(code = 7, msg = "invalid data")]
    Invalid,
    #[liaise(code = 8, msg = "I/O failure", source)]
    Io(std::io::Error),
}

pub fn registry() -> (&'static str, &'static [u16]) {
    (StorageCodes::PREFIX, Fault::ALL_CODES)
}

pub fn code(error: std::io::Error) -> u16 {
    Fault::from(error).code_id()
}
