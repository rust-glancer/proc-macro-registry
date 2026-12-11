pub mod settings {
    pub struct Config {
        pub volume: u8,
    }
}

#[derive(rust_patch::Patch)]
#[patch = "settings::Config"]
pub struct ConfigPatch {
    pub volume: Option<u8>,
}

pub fn patch(config: settings::Config, changes: ConfigPatch) -> settings::Config {
    rust_patch::Patch::apply(changes, config)
}
