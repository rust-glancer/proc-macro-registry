use safer_ffi_gen::enum_to_error_code;

#[enum_to_error_code]
pub enum Failure {
    Missing,
    Invalid(u8),
    Rejected { reason: u8 },
}

pub fn code(failure: &Failure) -> i32 {
    i32::from(failure)
}

const _: () = assert!(FailureCode::Rejected as i32 == -3);
