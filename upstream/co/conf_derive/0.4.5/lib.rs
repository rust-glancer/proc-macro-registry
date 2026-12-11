use conf::{Conf, Subcommands};

#[derive(Conf)]
pub struct Show {
    #[conf(long)]
    verbose: bool,
}

#[derive(Subcommands)]
pub enum Commands {
    #[conf(name = "show")]
    Show(Show),
}

#[derive(Conf)]
#[conf(name = "inspect", validation_predicate = valid)]
pub struct Main {
    #[conf(subcommands)]
    commands: Commands,
    #[arg(long, value_parser = parse_count, default_value = "7")]
    count: u32,
}

fn parse_count(value: &str) -> Result<u32, std::num::ParseIntError> {
    value.parse()
}

fn valid(_: &Main) -> Result<(), String> {
    Ok(())
}

pub fn parse() -> Result<Main, conf::Error> {
    Main::try_parse()
}
