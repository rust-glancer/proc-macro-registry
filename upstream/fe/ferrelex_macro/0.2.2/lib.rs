use ferrelex::{lexbuf::utf8::LexBuf, lexer::lex};

lex! {
    const LETTER: Regex = 'a'..='z';

    pub fn scan(buf: &mut LexBuf) -> &'static str {
        #[lexer]
        match buf {
            LETTER => "letter",
            eof => "end",
            _ => "other",
        }
    }
}
