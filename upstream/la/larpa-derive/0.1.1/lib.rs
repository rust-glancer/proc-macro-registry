use larpa::{Command, Error};

#[derive(Command)]
#[larpa(name = "cli", no_generate_tests)]
pub struct Cli {
    #[larpa(name = "--verbose", flag)]
    pub verbose: bool,
    #[larpa(name = "--port", default = "80")]
    pub port: u16,
}

#[derive(Command)]
#[larpa(name = "commands", no_generate_tests)]
pub enum Commands {
    List,
    #[larpa(name = "reset")]
    Restart,
}

pub fn from_arguments() -> Result<(Cli, Commands), Error> {
    Ok((
        Cli::try_from_iter(["cli", "--verbose"])?,
        Commands::try_from_iter(["commands", "reset"])?,
    ))
}
