use bpaf as runtime;
use bpaf::{Bpaf, OptionParser, Parser};

fn default_port() -> u16 {
    8080
}

#[derive(Debug, Bpaf)]
#[bpaf(options, generate(cli), path(runtime))]
pub struct Cli {
    #[bpaf(long, argument::<u16>("PORT"), fallback(default_port()))]
    pub port: u16,
}

#[derive(Debug, Bpaf)]
#[bpaf(command("show"), generate(show_parser), private)]
pub struct Show {
    #[bpaf(positional("ITEM"))]
    pub item: String,
}

pub fn parsers() -> (OptionParser<Cli>, impl Parser<Show>) {
    (cli(), show_parser())
}
