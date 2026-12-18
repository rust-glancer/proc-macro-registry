use miette::{Diagnostic as Report, LabeledSpan, SourceCode, SourceSpan};
use thiserror::Error;

#[derive(Debug, Error, Report)]
#[error("{kind}")]
pub struct ParseError {
    #[source_code]
    input: String,
    #[label("{}", label.unwrap_or("here"))]
    span: SourceSpan,
    label: Option<&'static str>,
    #[help]
    hint: Option<&'static str>,
    kind: Kind,
}

#[derive(Debug, Error, Report)]
pub enum Kind {
    #[error("missing name")]
    #[diagnostic(code(parser::name), severity(warn), help("Add a name"), url(docsrs))]
    Missing,
    #[error("extra token")]
    #[diagnostic(code(parser::extra))]
    Extra,
}

#[derive(Debug, Error, Report)]
#[error(transparent)]
#[diagnostic(transparent)]
pub struct Wrapper(ParseError);

pub fn inspect(error: &ParseError, wrapper: &Wrapper) {
    let _: Option<&dyn SourceCode> = error.source_code();
    let _: Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> = error.labels();
    let _: Option<miette::Severity> = error.kind.severity();
    let _ = error.kind.code();
    let _ = error.kind.url();
    let _ = wrapper.help();
}

#[test]
fn labels_and_help_are_available_on_the_wrapped_diagnostic() {
    let wrapper = Wrapper(ParseError {
        input: "value".to_owned(),
        span: (0, 5).into(),
        label: None,
        hint: Some("Add a name"),
        kind: Kind::Missing,
    });
    assert_eq!(wrapper.help().unwrap().to_string(), "Add a name");
    assert_eq!(wrapper.labels().unwrap().count(), 1);
}
