use winnow_args::{ArgGroup, Args, Occurrence, Subcommand, ValueEnum};

#[derive(Args)]
pub struct Cli {
    #[arg(long, parse_with = parse_count)]
    pub count: u64,
}

fn parse_count(text: &str) -> Result<u64, std::num::ParseIntError> {
    text.parse()
}

#[derive(Subcommand)]
pub enum Command {
    Status,
    Run(Cli),
}

#[derive(Occurrence)]
pub enum Flags {
    #[arg(short = 'v')]
    Verbose,
}

#[derive(ArgGroup)]
#[arg(name = "format")]
pub enum Format {
    #[arg(long = "plain")]
    Plain,
    Json,
}

#[derive(ValueEnum)]
#[arg(rename_all = "verbatim")]
pub enum Mode {
    Default,
    #[arg(name = "fast", alias = "quick")]
    Fast,
}
