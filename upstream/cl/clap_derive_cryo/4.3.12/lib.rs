#[derive(clap_cryo::Parser)]
pub struct Cli {
    #[arg(long)]
    pub count: u32,
}

#[derive(clap_cryo::Args)]
pub struct Common {
    #[arg(long)]
    pub verbose: bool,
}

#[derive(clap_cryo::Subcommand)]
pub enum Mode {
    Ping,
    Exit,
}

#[derive(Clone, clap_cryo::ValueEnum)]
pub enum Level {
    #[value(name = "first", alias = "one")]
    First,
    #[value(skip)]
    Hidden,
    Last,
}
