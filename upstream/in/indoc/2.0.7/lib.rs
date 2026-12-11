use std::fmt::{self, Write as _};

use indoc::{concatdoc, eprintdoc, formatdoc as render, panicdoc, printdoc, writedoc};

pub const HEADER: &str = concatdoc!(
    "
    package ",
    env!("CARGO_PKG_NAME"),
    "
    ready",
);

pub fn render_message(value: i32) -> String {
    render!(
        "
        value = {value}
        explicit = {next}",
        next = value + 1,
    )
}

pub fn print_message(value: i32) {
    let (): () = printdoc!("value = {value}");
    let (): () = eprintdoc!("value = {value}");
}

pub fn append_message(out: &mut String, value: i32) -> fmt::Result {
    writedoc!(out, "value = {value}")
}

pub fn panic_message(value: i32) -> ! {
    panicdoc!("unexpected value = {value}")
}
