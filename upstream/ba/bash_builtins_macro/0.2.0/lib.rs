use bash_builtins::{builtin_metadata, Args, Builtin, BuiltinOptions, Result};

#[derive(BuiltinOptions)]
pub enum Options {
    #[opt = 'q']
    Quiet,
    #[opt = 'n']
    Count(usize),
}

#[derive(Default)]
struct Counter;

impl Builtin for Counter {
    fn call(&mut self, _args: &mut Args) -> Result<()> {
        Ok(())
    }
}

builtin_metadata!(
    name = "counter",
    create = Counter::default,
    short_doc = "counter [options]",
);
