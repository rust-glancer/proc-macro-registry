use simplify_baml::{DeriveBamlClient, DeriveBamlSchema, baml_function};

#[derive(DeriveBamlSchema)]
pub enum Mode {
    Brief,
    Detailed,
}

#[derive(DeriveBamlClient)]
#[baml(provider = "OpenAI", model = "gpt-4o-mini")]
pub struct Client;

#[baml_function(client = "Client")]
fn summarize(text: String) -> String {
    "Summarize the supplied text."
}
