#![allow(dead_code)]

use miette::{Diagnostic as ReportDiagnostic, LabeledSpan, NamedSource, SourceSpan};
use thiserror::Error;

#[derive(Debug, Error, ReportDiagnostic)]
#[error("invalid value")]
#[diagnostic(
    code(config::invalid_value),
    severity(warning),
    help("Check the value"),
    url(docsrs)
)]
struct Input {
    #[source_code]
    text: NamedSource<String>,
    #[label(primary, "invalid value")]
    span: SourceSpan,
    #[label(collection)]
    others: Vec<LabeledSpan>,
    #[related]
    related: Vec<Leaf>,
    #[diagnostic_source]
    cause: Leaf,
}

#[derive(Debug, Error, ReportDiagnostic)]
#[error("bad item")]
struct Leaf(#[help] String);

#[derive(Debug, Error, ReportDiagnostic)]
#[error("wrapped item")]
#[diagnostic(forward(item), code(config::wrapped))]
struct Wrapper {
    item: Leaf,
}

#[derive(Debug, Error, ReportDiagnostic)]
enum Problem {
    #[error("missing item")]
    #[diagnostic(severity = "advice")]
    Missing,
    #[error(transparent)]
    #[diagnostic(transparent)]
    Invalid(Leaf),
}

fn inspect(input: &Input, wrapper: &Wrapper, problem: &Problem) {
    let _: Option<&dyn miette::SourceCode> = input.source_code();
    let _: Option<miette::Severity> = problem.severity();
    let _: Option<&dyn miette::Diagnostic> = input.diagnostic_source();
    let _ = input.labels();
    let _ = input.related();
    let _ = wrapper.help();
    let _ = miette::Report::new(Problem::Missing);
}

#[derive(Debug, Error, ReportDiagnostic)]
#[error(transparent)]
#[diagnostic(transparent)]
struct Transparent(Leaf);

#[derive(Debug, Error, ReportDiagnostic)]
#[error("wrapped item {0}")]
#[diagnostic(forward(1))]
struct Indexed(String, Leaf);

fn delegated_help(wrapper: &Transparent, indexed: &Indexed) {
    let _ = wrapper.help();
    let _ = indexed.help();
}

#[derive(Debug, Error, ReportDiagnostic)]
#[diagnostic(url(docsrs))]
enum ParseError {
    #[error("unexpected token")]
    #[diagnostic(code(parser::input), help("Remove the extra token"))]
    Extra(#[label(primary, "unexpected token")] SourceSpan),
    #[error("unexpected end")]
    #[diagnostic(code(parser::eof))]
    End {
        #[help]
        expected: String,
        #[source_code]
        text: String,
    },
}

fn inspect_parse_error(error: &ParseError) {
    let _ = error.code();
    let _ = error.url();
    let _ = error.help();
    let _ = error.labels();
    let _ = error.source_code();
}
