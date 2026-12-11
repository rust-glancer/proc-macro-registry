use interoptopus::lang::constant::ConstantInfo;
use interoptopus::lang::function::FunctionInfo;
use interoptopus::lang::types::TypeInfo;
use interoptopus::rt::Tokio;
use interoptopus::{AsyncRuntime, ffi};

#[derive(AsyncRuntime)]
pub struct Runtime {
    #[runtime]
    executor: Tokio,
}

#[ffi(export = "witness_interoptopus_add_one")]
pub fn add_one(value: u32) -> u32 {
    value + 1
}

#[ffi(opaque)]
pub struct Handle {
    pub value: u32,
}

interoptopus::plugin! {
    Plugin {
        fn add_one(value: u32) -> u32;
        fn reset();
    }
}

pub fn check(plugin: &Plugin) -> u32 {
    let _ = <Handle as TypeInfo>::id();
    let _ = <add_one as FunctionInfo>::id();
    plugin.reset();
    plugin.add_one(add_one(0))
}

#[ffi(name = "DEFAULT_COUNT", module = common)]
pub const COUNT: u32 = 3;

pub fn constant_id() -> interoptopus::inventory::ConstantId {
    <COUNT as ConstantInfo>::id()
}
