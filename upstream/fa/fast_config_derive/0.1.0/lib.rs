use fast_config::FastConfig;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, FastConfig, Serialize)]
pub struct Options {
    pub flag: bool,
}

pub fn save_as_json(
    options: &Options,
    path: impl AsRef<std::path::Path>,
) -> Result<(), fast_config::Error> {
    options.save_pretty(path, fast_config::Format::JSON)
}
