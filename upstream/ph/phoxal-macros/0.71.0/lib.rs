#[derive(serde::Deserialize, phoxal::Config)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default = "default_port", rename = "portNumber")]
    pub port: u32,
}

fn default_port() -> u32 {
    8080
}

#[phoxal::message(package = "sample.v1", schema_name = "Sample")]
pub struct Sample {
    #[phoxal(tag = 1)]
    pub value: u32,
}
