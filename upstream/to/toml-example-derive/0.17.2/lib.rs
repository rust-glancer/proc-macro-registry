use toml_example::TomlExample;

#[derive(TomlExample)]
pub struct Options {
    #[toml_example(default = 80, require)]
    pub port: Option<u16>,
    #[toml_example(nesting)]
    pub child: Child,
}

#[derive(TomlExample)]
pub struct Child {
    pub name: String,
}

pub fn render() -> String {
    Options::toml_example()
}
