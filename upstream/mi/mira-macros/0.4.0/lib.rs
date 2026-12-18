use mira::{Eval, EvalBuilder, eval};

#[eval]
pub fn greeting() -> EvalBuilder {
    Eval::new("greeting")
}
