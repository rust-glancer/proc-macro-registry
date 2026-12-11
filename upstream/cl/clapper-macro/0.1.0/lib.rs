use std::sync::{Arc, atomic::AtomicBool};

#[derive(clap::Parser)]
struct Options {}

#[derive(Debug)]
struct Failure;

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Failure")
    }
}

impl std::error::Error for Failure {}

impl clapper::ClapperError for Failure {
    fn exit_code(&self) -> i32 {
        1
    }
}

#[clapper::main]
async fn example(args: Options, terminated: Arc<AtomicBool>) -> clapper::ClapperResult<Failure> {
    let _ = (args, terminated);
    Ok(())
}

#[clapper::main]
fn parser_only(options: Options) -> clapper::ClapperResult<Failure> {
    let _ = (args, terminated);
    Ok(())
}
