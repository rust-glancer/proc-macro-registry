use textparse::{components::Char, Parse, Parser, Position, Span};

#[derive(Parse, Span)]
#[parse(name = "a pair")]
pub struct Pair {
    left: Char<'a'>,
    right: Char<'b'>,
}

#[derive(Parse, Span)]
pub enum Choice {
    Left(Char<'a'>),
    Right(Char<'b'>),
}

pub fn check(input: &str) -> Option<(Position, Position)> {
    let mut parser = Parser::new(input);
    let pair: Pair = parser.parse()?;
    Some((pair.start_position(), pair.end_position()))
}
