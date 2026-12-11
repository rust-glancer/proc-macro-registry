use clap::Parser;
use clap_main::clap_main;

#[derive(Parser)]
struct Options {
    #[arg(long)]
    name: String,
}

#[clap_main]
fn main(mut options: Options) -> std::io::Result<()> {
    use std::io::Write;
    options.name.make_ascii_uppercase();
    writeln!(std::io::stdout(), "{}", options.name)
}
