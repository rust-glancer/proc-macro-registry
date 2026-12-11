use cex::{Result, Throws};
use enumx::Enum;
use enumx::predefined::*;

pub type Failure = Throws!(std::io::Error, std::fmt::Error);
pub type ReadResult = Result!(u8 throws std::io::Error, std::fmt::Error);
