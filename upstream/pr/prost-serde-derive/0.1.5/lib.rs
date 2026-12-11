use prost_serde_derive::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[prost_serde_derive(use_default_for_missing_fields)]
pub struct Message {
    #[prost(string, tag = "1")]
    pub id: String,
    #[prost(bytes = "vec", tag = "2")]
    pub payload: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
pub enum Status {
    Ready,
}

impl Status {
    pub fn as_str_name(&self) -> &'static str {
        "READY"
    }

    pub fn from_str_name(name: &str) -> Option<Self> {
        (name == "READY").then_some(Self::Ready)
    }
}
