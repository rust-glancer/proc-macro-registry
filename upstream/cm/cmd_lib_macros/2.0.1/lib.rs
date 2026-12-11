use cmd_lib::{
    CmdChildren, CmdEnv, CmdResult, FunChildren, FunResult, cmd_die, run_cmd, run_fun, spawn,
    spawn_with_output, use_custom_cmd,
};

fn marker(_: &mut CmdEnv) -> CmdResult {
    Ok(())
}

pub fn register() {
    use_custom_cmd!(marker);
}

#[cmd_lib::main]
fn main() -> CmdResult {
    run_cmd!(marker)?;
    Ok(())
}

pub fn run(message: &str) -> CmdResult {
    run_cmd!(echo $message)
}

pub fn capture(message: &str) -> FunResult {
    run_fun!(echo $message)
}

pub fn launch() -> std::io::Result<CmdChildren> {
    spawn!(echo "sample")
}

pub fn launch_captured() -> std::io::Result<FunChildren> {
    spawn_with_output!(echo "sample")
}

pub fn fatal() -> ! {
    cmd_die!("witness")
}
