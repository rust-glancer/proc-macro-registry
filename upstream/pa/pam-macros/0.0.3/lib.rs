use pam_macros::pam_enum;

#[pam_enum]
pub enum Status {
    Unknown = -1,
    Success = 0,
    SystemError = 4,
}

pub fn status(value: i32) -> Status {
    Status::from(value)
}
