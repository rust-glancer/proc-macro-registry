use crol::{Navigable, VariantName, View};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Navigable, View)]
pub struct Options {
    #[serde(rename = "user-name")]
    pub user: String,
    pub timeout: u64,
}

#[derive(VariantName)]
pub enum Mode {
    #[crol(rename = "fast")]
    Quick,
    #[crol(rename = "exact")]
    Strict,
}
