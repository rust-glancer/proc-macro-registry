use clap_serde_derive::ClapSerde as ClapSerdeTrait;

fn initial_port() -> u16 {
    80
}

#[derive(clap_serde_proc::ClapSerde)]
pub struct Sub {
    #[arg(long)]
    pub name: String,
}

#[derive(clap_serde_proc::ClapSerde)]
pub struct Settings {
    #[arg(long)]
    #[default(initial_port())]
    pub port: u16,
    #[clap_serde]
    #[command(flatten)]
    pub sub: Sub,
}

#[derive(clap_serde_derive::ClapSerde)]
pub struct Unit;

pub fn parse() -> Settings {
    Settings::from_clap_with_args(["app", "--port", "81", "--name", "test"])
}
