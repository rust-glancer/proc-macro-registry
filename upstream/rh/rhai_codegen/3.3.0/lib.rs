#![allow(deprecated)]

use rhai as runtime;
use rhai::plugin::*;

#[derive(Clone, rhai::CustomType)]
#[rhai_type(name = "Counter", root = crate::runtime, extra = configure)]
pub struct Counter {
    #[rhai_type(get = count, readonly)]
    count: i64,
}

fn count(counter: &mut Counter) -> i64 {
    counter.count
}

fn configure(_: &mut rhai::TypeBuilder<Counter>) {}

#[export_module(root = "crate::runtime", manifest)]
mod fixture_plugin {
    pub fn scale(input: i64) -> i64 {
        input * 2
    }
}

#[export_fn(name = "triple", global)]
pub fn triple(input: i64) -> i64 {
    input * 3
}

pub fn fixture_module() -> rhai::Module {
    let mut module = exported_module!(fixture_plugin);
    combine_with_exported_module!(&mut module, "fixture", fixture_plugin);
    let _manifest = exported_manifest!(fixture_plugin);
    module
}

pub fn register(engine: &mut rhai::Engine, module: &mut rhai::Module) {
    register_exported_fn!(engine, "triple", triple);
    set_exported_fn!(module, "triple", triple);
    set_exported_global_fn!(module, "global_triple", triple);
    engine.build_type::<Counter>();
}

#[export_module]
mod default_plugin {
    pub fn triple(input: i64) -> i64 {
        input * 3
    }
}

pub fn default_module() -> rhai::Module {
    exported_module!(default_plugin)
}
