use marser::capture;
use marser::parser::{Parser, SingleTokenParser};

pub fn parse(input: &str) {
    let parser = capture!(bind!(SingleTokenParser::new('a'), value) => value);
    let _ = parser.parse_str(input);
}
