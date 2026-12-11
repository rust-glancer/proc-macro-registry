use ext_php_rs::builders::ModuleBuilder;
use ext_php_rs::prelude::{
    ZvalConvert, php_class, php_const, php_function, php_module, wrap_constant, wrap_function,
};

#[php_class]
pub struct Counter {
    pub value: i32,
}

#[derive(ZvalConvert)]
pub struct Account {
    pub name: String,
}

#[php_const]
#[php(name = "START")]
const FIRST: i32 = 0;

#[php_function]
#[php(name = "addOne")]
fn add_one(value: i32) -> i32 {
    value + 1
}

#[php_module]
fn module(module: ModuleBuilder) -> ModuleBuilder {
    module
        .function(wrap_function!(add_one))
        .constant(wrap_constant!(FIRST))
        .class::<Counter>()
}
