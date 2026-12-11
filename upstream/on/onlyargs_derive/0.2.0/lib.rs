use std::ffi::OsString;

#[derive(onlyargs_derive::OnlyArgs)]
#[footer = "Example footer"]
pub struct Cli {
    #[default(3)]
    pub count: usize,
    #[short('o')]
    pub output: Option<String>,
    #[long]
    pub verbose: bool,
    #[required]
    #[positional]
    pub inputs: Vec<String>,
}

pub fn parse(args: Vec<OsString>) -> Result<Cli, onlyargs::CliError> {
    <Cli as onlyargs::OnlyArgs>::parse(args)
}

pub fn help_text() -> &'static str {
    <Cli as onlyargs::OnlyArgs>::HELP
}
