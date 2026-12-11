#[derive(Debug, clap::Parser, clap_config_fallback::ConfigParser)]
pub struct Cli {
    #[arg(long)]
    pub port: u16,
    #[arg(long)]
    #[config(path)]
    pub file: Option<String>,
}

#[derive(Debug, clap::Args, clap_config_fallback::ConfigArgs)]
pub struct Server {
    #[arg(long)]
    pub workers: Option<usize>,
}

#[derive(Debug, clap::Subcommand, clap_config_fallback::ConfigSubcommand)]
pub enum Command {
    Start,
    Stop,
}
