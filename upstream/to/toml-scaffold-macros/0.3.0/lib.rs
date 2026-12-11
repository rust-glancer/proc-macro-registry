use toml_scaffold::TomlScaffold;

#[derive(schemars::JsonSchema, serde::Serialize, toml_scaffold_macros::TomlScaffold)]
pub struct Config {
    #[format("inline")]
    pub sections: Options,
}

#[derive(schemars::JsonSchema, serde::Serialize, toml_scaffold_macros::TomlScaffold)]
pub struct Options {}
