use display_adapter::display_adapter;
use std::fmt::{self, Formatter};

#[display_adapter]
pub fn show(out: &mut Formatter<'_>, value: &str) -> fmt::Result {
    out.write_str(value)
}

#[display_adapter]
pub fn join(left: &str, right: &str, out: &mut Formatter<'_>) -> fmt::Result {
    write!(out, "{left}{right}")
}
