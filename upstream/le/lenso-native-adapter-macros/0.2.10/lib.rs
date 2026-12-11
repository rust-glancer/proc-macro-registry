use lenso_native_adapter::NativePluginDefinition;

#[lenso_native_adapter::plugin(id = "example.lookup", root_slot = "tools", consumer)]
#[derive(Debug)]
pub struct Plugin {}

#[derive(lenso_native_adapter::PluginConfig)]
pub struct Settings {
    #[lenso(default = 4)]
    #[serde(rename = "limit")]
    pub max: u32,
}

pub fn check() -> (&'static str, &'static str) {
    Plugin::link();
    (Plugin::PACKAGE_ID, PLUGIN_DESCRIPTOR_JSON)
}
