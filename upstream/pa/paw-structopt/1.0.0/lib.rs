#[derive(paw_structopt::StructOpt, structopt::StructOpt)]
pub struct Options {
    #[structopt(long)]
    verbose: bool,
}

#[derive(paw_structopt::StructOpt, structopt::StructOpt)]
pub enum Command {
    Open { path: String },
    List,
}

pub fn parse() -> Result<Options, std::io::Error> {
    <Options as paw::ParseArgs>::parse_args()
}
