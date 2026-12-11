use keepcrafting_companion_plugin_sdk::{FunctionType, PluginInputs, PluginSelect};

#[derive(PluginInputs)]
pub enum Mode {
    #[plugin_input(label = "Quick run")]
    Fast,
}

#[derive(FunctionType)]
pub struct Options {
    #[function(default = 5)]
    pub count: Option<u32>,
}

pub fn modes() -> Vec<keepcrafting_companion_plugin_sdk::SelectOption> {
    Mode::options()
}
