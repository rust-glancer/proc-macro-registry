#[derive(serde::Deserialize, gonfig_derive::Gonfig)]
#[gonfig(env_prefix = "APP")]
pub struct Settings {
    pub address: String,
}
