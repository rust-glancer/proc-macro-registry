use fang_derive_error::ToFangError;
use std::fmt::Debug;

pub struct FangError {
    pub description: String,
}

#[derive(Debug, ToFangError)]
pub enum Failure {
    Missing,
    Invalid(String),
}

#[derive(Debug, ToFangError)]
pub struct Status {
    pub code: u16,
}
