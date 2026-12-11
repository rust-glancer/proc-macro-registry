use neon::prelude::{ModuleContext, NeonResult};

#[neon::main]
fn initialize(mut cx: ModuleContext) -> NeonResult<()> {
    neon::registered().export(&mut cx)?;
    Ok(())
}

#[neon::export(name = "addOne")]
fn add_one(value: f64) -> f64 {
    value + 1.0
}

#[neon::export(name = "greeting")]
const GREETING: &str = "Hello";
