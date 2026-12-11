#![allow(dead_code)]

use orion_error::reason::{DomainReason, ErrorCategory};
use orion_error::{ErrorCode, ErrorIdentityProvider, OrionError, UnifiedReason};

const BASIC: i32 = 401;

#[derive(ErrorCode)]
enum Status {
    #[orion_error(code = BASIC)]
    Denied,
}

#[derive(ErrorIdentityProvider)]
#[orion_error(identity = "conf.requires_token")]
struct RequiresToken;

#[derive(Debug, PartialEq, OrionError)]
enum Reason {
    #[orion_error(identity = "biz.invalid_name", message = "Invalid name")]
    InvalidName,
    #[orion_error(transparent)]
    BuiltIn(UnifiedReason),
}

fn check() {
    let _: i32 = Status::Denied.error_code();
    let _: ErrorCategory = RequiresToken.error_category();
    let _: &'static str = Reason::InvalidName.stable_code();
    fn domain(_: impl DomainReason) {}
    domain(Reason::validation_error());
}
