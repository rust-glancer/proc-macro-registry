use lib_conf::LibConfig;

#[derive(Debug, Clone, LibConfig)]
#[config(example_field_name = "client")]
pub struct ClientConfig {
    name: String,
    #[config(copy, default = 443)]
    port: u16,
    label: Option<String>,
}

pub fn settings() -> ClientConfig {
    ClientConfig::builder(String::from("example"))
        .label(Some(String::from("test")))
        .build()
}
