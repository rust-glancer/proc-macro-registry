use datafusion_doc::Documentation;
use datafusion_macros::user_doc;

#[user_doc(
    doc_section(label = "Example Functions"),
    description = "Echo a value.",
    syntax_example = "echo(value)",
    argument(name = "value", description = "The value to return.")
)]
pub struct Echo;

pub fn documentation() -> Option<&'static Documentation> {
    static ECHO: Echo = Echo;
    ECHO.doc()
}
