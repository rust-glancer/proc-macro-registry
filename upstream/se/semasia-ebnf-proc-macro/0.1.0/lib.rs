use semasia::*;

#[grammar]
mod grammar {
    use super::*;

    #[non_terminal]
    #[start_symbol]
    pub type Expression = usize;

    #[regex(r"\d+", parse)]
    pub type Number = usize;

    ebnf!(Literal: Expression -> Number, |number| number);
}
