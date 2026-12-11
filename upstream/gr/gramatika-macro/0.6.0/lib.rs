use gramatika::{Span, Substr};

#[derive(gramatika::Token, gramatika::Lexer, gramatika::DebugLispToken)]
pub enum Word {
    #[pattern = "[a-z]+"]
    Alpha(Substr, Span),
    #[discard]
    #[pattern = "[ ]+"]
    Spaces(Substr, Span),
}

#[derive(gramatika::DebugLisp)]
pub struct Node {
    pub word: Word,
    pub separator: Option<Word>,
}

pub fn word_match(input: &str) -> Option<(usize, usize)> {
    gramatika::regex!(r"[a-z]+", r"[0-9]+").find(input.as_bytes())
}

pub fn scan(input: gramatika::SourceStr) -> Option<Word> {
    let mut lexer = Lexer::new(input);
    lexer.scan_token()
}
