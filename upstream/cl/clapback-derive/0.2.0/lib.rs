use clapback::{Args, Command, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Args)]
pub struct Arguments {
    #[arg(long)]
    pub verbose: bool,
}

#[derive(Command)]
#[command(program = "inspect")]
pub struct Inspect {
    #[command(current_dir)]
    pub directory: Option<PathBuf>,
    pub file: PathBuf,
}

#[derive(Subcommand)]
pub enum Sub {
    #[command(name = "check")]
    Check,
}

#[derive(ValueEnum)]
pub enum Mode {
    #[value(name = "check")]
    Check,
}
