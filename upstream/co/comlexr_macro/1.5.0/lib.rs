use comlexr::{Executor, cmd, cmd_mut, pipe};
use std::process::Command;

pub fn commands(message: &str) -> Command {
    let mut command = cmd!("echo", message);
    let _ = cmd_mut!(&mut command, "done");
    command
}

pub fn pipeline() -> Executor<'static, [u8]> {
    pipe!(cmd!("echo", "ready"))
}
