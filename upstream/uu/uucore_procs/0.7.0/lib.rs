use uucore::error::UResult;

#[uucore::main(no_signals)]
pub fn uumain(args: impl uucore::Args) -> UResult<()> {
    drop(args);
    Ok(())
}

pub fn run(args: impl uucore::Args) -> i32 {
    uumain(args)
}
