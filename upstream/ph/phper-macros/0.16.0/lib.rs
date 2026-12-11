use phper::modules::Module;
use phper_macros::php_get_module;

#[php_get_module]
pub fn get_module() -> Module {
    Module::new("demo", "1", "team")
}
