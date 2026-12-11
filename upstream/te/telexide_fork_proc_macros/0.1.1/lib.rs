use telexide_fork::prelude::*;

#[command(name = "ready", description = "Local readiness")]
pub async fn readiness(_context: Context, _message: Message) -> CommandResult {
    Ok(())
}

#[prepare_listener]
pub async fn listener(number: u16) {
    let _ = number;
}

pub fn check() -> (&'static str, &'static str) {
    let options = readiness_COMMAND.options;
    (options.name, options.description)
}
