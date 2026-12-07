fn parse(s: &str) -> Result<u32, std::num::ParseIntError> { s.parse() }

#[derive(clap::Parser)]
pub struct Options { #[arg(value_parser = parse)] count: u32 }
