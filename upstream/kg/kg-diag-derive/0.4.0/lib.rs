#![feature(specialization)]

use kg_diag::{Detail, Severity};
use kg_diag_derive::Detail;
use std::fmt::{self, Display};

#[derive(Debug, Detail)]
#[diag(code_offset = 1000)]
pub enum Diagnostic {
    #[diag(code = 15, severity = 'W')]
    First(u32),
    Second,
}

impl Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub fn describe(value: &Diagnostic) -> (u32, Severity) {
    (value.code(), value.severity())
}
