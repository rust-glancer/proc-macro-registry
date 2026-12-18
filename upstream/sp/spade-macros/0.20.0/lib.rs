use spade_common::location_info::Loc;
use spade_macros::{IntoDiagnostic, IntoSubdiagnostic, trace_parser, trace_typechecker};

#[derive(IntoDiagnostic)]
#[diagnostic(error, "invalid token")]
pub struct InvalidToken {
    #[diagnostic(primary)]
    pub location: Loc<()>,
}

#[derive(IntoSubdiagnostic)]
#[diagnostic(suggestion, "add opening bracket")]
pub struct AddBracket {
    #[diagnostic(replace, "[")]
    pub location: Loc<()>,
}

type Result<T> = std::result::Result<T, String>;

enum ParseStackEntry {
    Enter(String),
    ExitWithDiagnostic(String),
    Exit,
}

enum TraceStackEntry {
    Enter(String),
    Exit,
}

struct TraceStack;

impl TraceStack {
    fn push(&self, message: impl FnOnce() -> TraceStackEntry) {
        let _ = message();
    }
}

struct Owned {
    trace_stack: TraceStack,
}

pub struct Parser {
    parse_stack: Vec<ParseStackEntry>,
    owned: Owned,
}

impl Parser {
    #[trace_parser]
    pub fn accept(&mut self, token: u8) -> Result<u8> {
        Ok(token)
    }

    #[trace_typechecker]
    pub fn check(&self) -> Result<()> {
        Ok(())
    }
}
