use polywrap_core::invoker::Invoker;
use polywrap_plugin::{PluginError, WrapManifest, plugin_impl};
use std::sync::Arc;

pub struct Counter;

fn get_manifest() -> WrapManifest {
    unimplemented!()
}

#[plugin_impl]
impl Counter {
    pub fn increment(
        &mut self,
        count: &u32,
        _invoker: Arc<dyn Invoker>,
    ) -> Result<u32, PluginError> {
        Ok(count + 1)
    }
}
