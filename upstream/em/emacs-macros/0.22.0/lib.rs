use emacs::{CallEnv, Env, Result, Value};

#[emacs::module(name = "metrics")]
fn initialize(_: &Env) -> Result<()> {
    Ok(())
}

#[emacs::defun]
fn measure(count: i64, label: String) -> Result<i64> {
    Ok(count + label.len() as i64)
}

pub fn check(env: &CallEnv) -> Result<Value<'_>> {
    __emr_O_measure(env)
}
