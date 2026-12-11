use apollo_errors::Error;
use miette::Diagnostic;

#[derive(Debug, Error, Diagnostic)]
#[error("Missing {field}")]
#[diagnostic(code(request::missing))]
#[http_status(404)]
pub struct Missing {
    pub field: String,
}
