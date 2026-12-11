#![allow(deprecated)]

use serenity::framework::standard::macros::{check, command, group, help, hook};
use serenity::framework::standard::{
    Check, Command, CommandGroup, CommandResult, HelpCommand, Reason,
};

#[check]
#[display_in_help(false)]
async fn permitted() -> Result<(), Reason> {
    Ok(())
}

#[command]
#[aliases("p")]
#[num_args(0)]
#[checks(permitted)]
async fn ping() -> CommandResult {
    Ok(())
}

#[group]
#[commands(ping)]
pub struct Admin;

#[help]
#[suggestion_text("Did you mean {}?")]
async fn guide() -> CommandResult {
    Ok(())
}

#[hook]
pub async fn startup() {}

pub fn generated_items() -> (
    &'static Command,
    &'static CommandGroup,
    &'static Check,
    &'static HelpCommand,
) {
    (&PING_COMMAND, &ADMIN_GROUP, &PERMITTED_CHECK, &GUIDE)
}
