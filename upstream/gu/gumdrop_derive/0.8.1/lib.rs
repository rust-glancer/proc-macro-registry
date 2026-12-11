use gumdrop::{Options, ParsingStyle};

#[derive(Options)]
pub struct Flags {
    #[options(long = "size", default = "4", parse(try_from_str = "parse_size"))]
    pub size: usize,
    #[options(free)]
    pub files: Vec<String>,
}

fn parse_size(input: &str) -> Result<usize, std::num::ParseIntError> {
    input.parse()
}

pub fn parse_flags(args: &[String]) -> Result<Flags, gumdrop::Error> {
    Flags::parse_args(args, ParsingStyle::AllOptions)
}

#[derive(Options)]
pub enum Command {
    #[options(name = "serve", help = "Start the server")]
    RunServer(Flags),
}

pub fn help(name: &str) -> Option<&'static str> {
    Command::command_usage(name)
}
