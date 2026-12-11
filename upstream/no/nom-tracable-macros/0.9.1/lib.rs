use nom::bytes::complete::take;
use nom::IResult;
use nom_locate::LocatedSpan;
use nom_tracable::{tracable_parser, TracableInfo};

type Span<'a> = LocatedSpan<&'a str, TracableInfo>;

#[tracable_parser]
pub fn word<'a>(input: Span<'a>, length: usize) -> IResult<Span<'a>, Span<'a>> {
    take(length)(input)
}
