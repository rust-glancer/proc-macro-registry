#![allow(dead_code)]

use parse_display::{Display, FromStr};

#[derive(Display, FromStr)]
struct Value<T>(T);

#[derive(Display, FromStr)]
#[display(style = "snake_case")]
enum Response {
    AlreadyReady,
    #[display("code {0}")]
    Code(u16),
    #[display("unknown")]
    #[from_str(ignore)]
    Other(u16),
}

#[derive(FromStr)]
#[display(crate = parse_display)]
#[from_str(regex = "(?<label>[0-9]+)")]
struct Record {
    label: u8,
}

fn check() {
    let _: String = Value(42).to_string();
    let _: Result<Value<u8>, parse_display::ParseError> = "42".parse();
    let _: Result<Response, parse_display::ParseError> = "already_ready".parse();
    let _: Result<Record, parse_display::ParseError> = "23".parse();
}
