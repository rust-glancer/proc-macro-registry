use nom::{character::complete::char, IResult};
use nom_packrat::{init, packrat_parser, storage};

storage!(String);

#[packrat_parser]
pub fn parser(s: &str) -> IResult<&str, String> {
    let (rest, first) = char('a')(s)?;
    Ok((rest, first.to_string()))
}

pub fn twice(input: &str) -> IResult<&str, String> {
    init!();
    let _ = parser(input)?;
    parser(input)
}
