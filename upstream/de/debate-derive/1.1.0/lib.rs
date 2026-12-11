use debate::{FromArgs, Usage};

#[derive(FromArgs, Usage)]
struct Args {}

#[debate::main]
pub fn run(args: Args) {
    let _ = args;
}
