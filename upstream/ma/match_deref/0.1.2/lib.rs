use match_deref::match_deref;

pub fn literal(value: &String) -> bool {
    match_deref! {
        match value {
            Deref @ "ready" => true,
            _ => false,
        }
    }
}

pub fn guarded(value: &String) -> Option<&str> {
    match_deref! {
        match value {
            Deref @ inner if !inner.is_empty() => Some(inner),
            _ => None,
        }
    }
}

pub enum Token {
    Word(String),
    End,
}

pub fn nested(value: &Token) -> bool {
    use Token::Word;
    match_deref! {
        match value {
            Word(Deref @ "ready") => true,
            _ => false,
        }
    }
}
