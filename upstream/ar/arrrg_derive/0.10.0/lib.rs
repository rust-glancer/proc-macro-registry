use arrrg::CommandLine;
use arrrg_derive::CommandLine;

#[derive(Default, Eq, PartialEq, CommandLine)]
pub struct Shared {
    #[arrrg(flag, "Print more")]
    verbose: bool,
}

#[derive(Default, Eq, PartialEq, CommandLine)]
pub struct Args {
    #[arrrg(nested)]
    shared_args: Shared,
    #[arrrg(opt, "Name", "NAME")]
    name: Option<String>,
    #[arrrg(required, "Port", "PORT")]
    port: u16,
}

pub fn add_arguments(args: &Args, opts: &mut getopts::Options) {
    args.add_opts(None, opts);
}
