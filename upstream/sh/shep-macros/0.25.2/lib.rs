use shep_client::dogs::{config_schema, dog_config};

#[dog_config]
#[derive(serde::Deserialize, schemars::JsonSchema)]
pub struct Config {
    #[shep(secret, dog_wide)]
    #[serde(rename = "api-token")]
    pub token: String,
}

#[dog_config]
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind")]
pub enum Sink {
    Slack {
        #[shep(secret)]
        url: String,
    },
    None,
}

#[dog_config]
pub struct Plain;

pub fn schema() -> schemars::Schema {
    config_schema::<Config>()
}

#[dog_config]
#[derive(serde::Deserialize, schemars::JsonSchema)]
pub struct GenericConfig<T> {
    #[shep(secret)]
    pub token: T,
}

pub fn generic_schema() -> schemars::Schema {
    config_schema::<GenericConfig<String>>()
}
