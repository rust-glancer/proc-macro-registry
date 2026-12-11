#![allow(dead_code)]

use pear::input::{Pear, Result, Text};
use pear::macros::{parser, switch};

#[parser]
fn token<'a>(input: &mut Pear<Text<'a>>) -> Result<char, Text<'a>> {
    pear::parsers::eat('x')?;
    'x'
}

#[parser]
fn optional<'a>(input: &mut Pear<Text<'a>>) -> Result<char, Text<'a>> {
    switch! {
        value @ token() => value,
        _ => 'y',
    }
}
