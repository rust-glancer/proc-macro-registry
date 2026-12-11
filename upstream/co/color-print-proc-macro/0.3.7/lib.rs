#![allow(dead_code)]

use color_print::{
    ceprint, ceprintln, cformat as format_color, cprint, cprintln, cstr, cwrite, cwriteln, untagged,
};
use std::fmt::Write as _;

const HELP: &str = cstr!("<g>Help</>");
const PLAIN: &str = untagged!("<g>Help</>");

fn check(n: u16) -> std::fmt::Result {
    let _: String = format_color!("<g>{value}</>", value = n);
    let _: () = cprint!("<b>{}</>", n);
    let _: () = cprintln!("<b>{}</>", n);
    let _: () = ceprint!("<b>{}</>", n);
    let _: () = ceprintln!("<b>{}</>", n);
    let mut buffer = String::new();
    cwrite!(&mut buffer, "<b>{}</>", n)?;
    cwriteln!(&mut buffer, "<b>{}</>", n)?;
    Ok(())
}
