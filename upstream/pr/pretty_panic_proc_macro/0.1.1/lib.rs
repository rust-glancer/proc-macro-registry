fn print_error(error: &std::io::Error) -> String {
    error.to_string()
}

fn print_panic(_: &std::panic::PanicHookInfo<'_>, message: String) -> String {
    message
}

#[pretty_panic_proc_macro::pretty_panic(panic_formatter = print_panic, formatter = print_error)]
fn main() -> std::result::Result<(), std::io::Error> {
    Ok(())
}
