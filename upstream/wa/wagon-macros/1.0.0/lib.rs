#[wagon_macros::new_unspanned]
pub struct Leaf {
    pub id: u32,
    pub ready: bool,
}

pub fn sample() -> Leaf {
    wagon_macros::unspanned_tree!(Leaf { id: 5, ready: true })
}

pub struct Lexer;

impl wagon_utils::Spannable for Lexer {
    fn span(&self) -> wagon_utils::Span {
        wagon_utils::Span::default()
    }
}

pub enum Entry {
    One,
    Two,
}

impl std::fmt::Display for Entry {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::One => "one",
            Self::Two => "two",
        };
        formatter.write_str(name)
    }
}

pub enum WagParseError {
    Unexpected {
        span: wagon_utils::Span,
        offender: Entry,
        expected: Vec<String>,
    },
}

pub fn select(lexer: &Lexer, token: Entry) -> Result<(), WagParseError> {
    wagon_macros::match_error!(match token {
        #[expect("two")]
        Entry::Two => Ok(()),
    })
}

pub enum Math {
    Add,
    Subtract,
}

pub enum Tokens {
    MathToken(Math),
    Other,
}

pub trait TokenMapper: Sized {
    fn token_to_enum(token: &Tokens) -> Option<Self>;
}

#[derive(wagon_macros::TokenMapper)]
pub enum Operator {
    Add,
    Subtract,
}

pub fn operator(token: &Tokens) -> Option<Operator> {
    Operator::token_to_enum(token)
}
