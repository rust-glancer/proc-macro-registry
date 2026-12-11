use std::fmt::{Result as FormatResult, Write as _};

pub const LABEL: &str = docstr::docstr!(
    /// First line
    /// Second line
);

pub fn label(value: u32) -> String {
    docstr::docstr!(format!
        /// Item
        /// Number {}
        value
    )
}

pub fn write_label(output: &mut String, value: u32) -> FormatResult {
    docstr::docstr!(::std::write! output,
        /// Value {}
        value,
    )
}
