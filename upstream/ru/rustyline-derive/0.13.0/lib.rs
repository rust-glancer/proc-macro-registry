use rustyline::completion::{Completer, Pair};
use rustyline::highlight::MatchingBracketHighlighter;
use rustyline::hint::{Hinter, HistoryHinter};
use rustyline::validate::MatchingBracketValidator;
use rustyline::{
    Completer as DeriveCompleter, Helper, Highlighter, Hinter as DeriveHinter, Validator,
};

pub struct Pairs;

impl Completer for Pairs {
    type Candidate = Pair;
}

#[derive(DeriveCompleter, DeriveHinter, Highlighter, Validator, Helper)]
pub struct Shell {
    #[rustyline(Completer)]
    pub completion: Pairs,
    #[rustyline(Hinter)]
    pub hints: HistoryHinter,
    #[rustyline(Highlighter)]
    pub highlight: MatchingBracketHighlighter,
    #[rustyline(Validator)]
    pub validation: MatchingBracketValidator,
}

pub fn shell<T: rustyline::Helper + Completer<Candidate = Pair> + Hinter<Hint = String>>() {}
pub fn check_shell() {
    shell::<Shell>();
}

#[derive(DeriveCompleter, DeriveHinter, Highlighter, Validator, Helper)]
pub struct DefaultShell;

pub fn default_shell<
    T: rustyline::Helper + Completer<Candidate = String> + Hinter<Hint = String>,
>() {
}
pub fn check_default_shell() {
    default_shell::<DefaultShell>();
}
