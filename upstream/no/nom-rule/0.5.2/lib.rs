use nom::{bytes::complete::tag, character::complete::alpha1, IResult, Parser};
use nom_rule::rule;

fn match_text<'a>(
    input: &'static str,
) -> impl Parser<&'a str, Output = &'a str, Error = nom::error::Error<&'a str>> {
    tag(input)
}

pub fn parse(input: &str) -> IResult<&str, (&str, &str, &str)> {
    rule!("let " ~ #alpha1 ~ ";").parse(input)
}
