#![no_std]

use core::fmt;

use thiserror_core2::Error;

#[derive(Debug, Error)]
#[error("missing data")]
pub struct Missing;

#[derive(Debug)]
pub struct Source;

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("failed")
    }
}

impl core2::error::Error for Source {}

#[derive(Debug, Error)]
pub enum Problem {
    #[error("missing data")]
    Missing,
    #[error("wrapped error")]
    Wrapped(#[from] Source),
}
