use ptx_syntax_proc_macros::{Spanned, c, cclosure, err, func, ok, okmap};

pub mod parser {
    pub type Span = (usize, usize);

    pub struct PtxParseError {
        pub kind: &'static str,
        pub span: Span,
    }
}

pub mod span {
    pub trait Spanned {
        fn span(&self) -> crate::parser::Span;
        fn set_span(&mut self, span: crate::parser::Span);
    }
}

#[derive(Spanned)]
pub enum Token {
    Word { span: parser::Span, text: String },
    End { span: parser::Span },
}

pub fn word(span: parser::Span, text: String) -> Token {
    c!(Token::Word { text })
}

pub fn parsed(span: parser::Span, ok: bool) -> Result<Token, parser::PtxParseError> {
    if ok {
        ok!(Token::End)
    } else {
        err!("invalid token")
    }
}

pub fn mapped(span: parser::Span) -> Token {
    let make = cclosure!(Token::Word { text });
    let _ = okmap!(Token::End {})((), span) as Result<Token, ()>;
    let _ = func!(|count| count + span.0)(1, span);
    make(String::new(), span)
}
