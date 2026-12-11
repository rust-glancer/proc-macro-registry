use std::fmt;

use lumi_core::diagnostics::Span;
use lumi_macros::{TokenClassify, lumi_diagnostic, span, span_opt_ref};

#[span]
pub struct Node {
    pub span: Span,
}

#[span_opt_ref(vis = pub(crate))]
pub struct Missing {
    pub span: Option<Span>,
}

#[derive(TokenClassify)]
pub enum Token {
    #[token_class(keyword)]
    Let,
    #[token_class(operator, delimiter)]
    Slash,
}

#[span_opt_ref]
#[lumi_diagnostic]
pub enum Error {
    Empty,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("empty")
    }
}
