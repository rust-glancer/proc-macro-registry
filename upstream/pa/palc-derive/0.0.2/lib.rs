use palc::{Args, Parser, Subcommand, ValueEnum};

const ABOUT: &str = "PALC example";

fn default_port() -> u16 {
    8080
}

#[derive(Args)]
pub struct Network {
    #[arg(long, default_value_t = default_port())]
    pub port: u16,
}

#[derive(ValueEnum)]
pub enum Mode {
    #[value(name = "quick")]
    Fast,
    Full,
}

#[derive(Subcommand)]
pub enum Command {
    Start(Network),
    Stop,
}

#[derive(Parser)]
#[command(long_about = ABOUT)]
pub struct Cli {
    #[arg(long, short)]
    pub verbose: bool,
    #[arg(long, value_enum)]
    pub mode: Option<Mode>,
    #[command(subcommand)]
    pub command: Option<Command>,
}
