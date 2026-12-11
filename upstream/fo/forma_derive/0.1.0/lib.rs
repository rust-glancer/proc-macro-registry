use forma_derive::{Deserialize, Schema, Serialize};

#[derive(Deserialize, Schema, Serialize)]
pub struct Config {
    pub host: String,
    pub port: Option<u16>,
}

#[derive(Deserialize, Schema, Serialize)]
pub struct Empty;

#[derive(Schema)]
pub enum Mode {
    Base,
    Advanced,
}
