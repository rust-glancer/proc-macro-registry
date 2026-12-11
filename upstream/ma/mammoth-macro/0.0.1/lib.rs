use mammoth_macro::mammoth_module;
use mammoth_setup::prelude::{AsyncLoggerReference, Error, Log, Logger, MammothInterface};

fn construct(_config: Option<toml::Value>) -> Module {
    Module
}

#[mammoth_module(construct)]
pub struct Module;

impl MammothInterface for Module {
    fn on_validation(&self, _logger: &mut Logger) -> Result<(), Error> {
        Ok(())
    }
}

impl Log for Module {
    fn register_logger(&mut self, _logger: AsyncLoggerReference) {}

    fn retrieve_logger(&self) -> Option<AsyncLoggerReference> {
        None
    }
}
