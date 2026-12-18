#![no_std]

#[ostd::main]
fn boot() {}

#[ostd::early_cmdline_parser]
const fn parse(_: &str) -> ostd::boot::EarlyCmdline {
    panic!("not part of this witness")
}
