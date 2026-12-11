use clap_noun_verb_macros::{declare_span, noun, span, verb};

declare_span!(PROCESS, "process_request");

#[verb("show", "status")]
pub fn show(#[arg(short = 'n')] name: String) -> clap_noun_verb::Result<String> {
    Ok(name)
}

#[noun("services")]
pub fn legacy() {}

pub fn process(name: String) -> String {
    span!(PROCESS, { name.to_uppercase() })
}
