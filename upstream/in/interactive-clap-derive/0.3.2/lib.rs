use interactive_clap::{InteractiveClap, ToCliArgs};

#[derive(Debug, Clone, InteractiveClap)]
pub struct Args {
    #[interactive_clap(long)]
    verbose: bool,
    name: String,
}

#[derive(ToCliArgs)]
pub enum Action {
    Quit,
}

pub fn arguments() -> Result<CliArgs, clap::Error> {
    Args::try_parse_from(["program", "Sam"])
}
