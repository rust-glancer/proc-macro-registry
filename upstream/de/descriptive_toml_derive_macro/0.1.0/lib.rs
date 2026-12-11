use descriptive_toml_derive::TomlConfig;

#[derive(Default, TomlConfig)]
pub struct Options {
    #[description = "Maximum pending entries"]
    #[example = "16"]
    pub max_pending: Option<u16>,
}

pub fn sample() -> String {
    Options {
        max_pending: Some(16),
    }
    .to_string_pretty_toml()
}
