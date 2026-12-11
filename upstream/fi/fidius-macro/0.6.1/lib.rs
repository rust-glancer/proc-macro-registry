use fidius::PluginError;

#[fidius::plugin_interface(version = 2, buffer = PluginAllocated)]
pub trait Greeter: Send + Sync {
    fn greet(&self, name: String) -> String;
    fn count(&self) -> u32;
}

#[fidius::host_interface(version = 3)]
pub trait Status: Send + Sync {
    fn lookup(&self, id: u32) -> Result<String, PluginError>;
}
