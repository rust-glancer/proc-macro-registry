#[paw::main]
pub fn main(mut args: paw::Args) -> std::io::Result<()> {
    let _ = args.next();
    Ok(())
}

pub fn invoke() -> std::io::Result<()> {
    main()
}
