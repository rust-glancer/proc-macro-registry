use std::fmt::{self, Write};

use clml::{cformat, cformatdoc, cstr, cwrite, cwritedoc, cwriteln, cwritelndoc, untagged};

pub const COLORED: &str = cstr!("<g>green</>");
pub const PLAIN: &str = untagged!("<g>green</>");

pub fn format_name(name: &str) -> String {
    cformat!("<g>{name}</>")
}

pub fn format_doc(name: &str) -> String {
    cformatdoc!(
        "
            <g>{name}</>
        "
    )
}

pub fn write_names(out: &mut String, name: &str) -> fmt::Result {
    cwrite!(out, "<g>{}</>", name)?;
    cwriteln!(out, "<g>{who}</>", who = name)?;
    cwritedoc!(out, "<g>{name}</>")?;
    cwritelndoc!(out, "<g>{name}</>")
}
