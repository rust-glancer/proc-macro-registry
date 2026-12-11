#[derive(clap::ArgEnum)]
pub enum Mode {
    #[clap(name = "quick", alias = "q")]
    Fast,
    #[clap(name = "slow")]
    Slow,
}

#[derive(clap::Subcommand)]
pub enum Command {
    Status,
    Set { value: String },
}

#[derive(clap::Clap)]
pub struct Options {
    #[clap(arg_enum)]
    pub mode: Mode,
    #[clap(subcommand)]
    pub command: Option<Command>,
}

#[derive(clap::IntoApp)]
pub struct Profile {
    pub label: String,
}

pub fn command_line() -> clap::App<'static> {
    <Options as clap::IntoApp>::into_app()
}
