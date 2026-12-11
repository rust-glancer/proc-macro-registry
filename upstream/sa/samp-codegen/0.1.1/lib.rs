use samp::prelude::*;
use samp_codegen::{initialize_plugin, native};

pub struct Plugin;

impl SampPlugin for Plugin {}

impl Plugin {
    #[native(name = "Greet")]
    pub fn greet(&mut self, _amx: &Amx, _text: AmxString) -> AmxResult<bool> {
        Ok(true)
    }
}

initialize_plugin!(
    natives: [Plugin::greet],
    { Plugin }
);
