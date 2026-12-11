use lexgen::lexer;
use lexgen_util::{LexerError, Loc};

#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    Digit,
}

lexer! {
    pub Lexer -> Token;
    let digit = ['0'-'9'];

    rule Init {
        $digit+ = Token::Digit,
    }
}

pub fn first(
    input: &str,
) -> Option<Result<(Loc, Token, Loc), LexerError<std::convert::Infallible>>> {
    Lexer::new(input).next()
}

pub struct State;

lexer! {
    pub Stateful(State) -> Token;

    rule Init {
        '0' = Token::Digit,
    }
}

pub fn first_stateful(
    input: &str,
) -> Option<Result<(Loc, Token, Loc), LexerError<std::convert::Infallible>>> {
    Stateful::new_with_state(input, State).next()
}
