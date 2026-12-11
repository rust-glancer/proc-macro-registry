use serde::{Deserialize, Serialize};
use serde_diff::SerdeDiff;

#[derive(SerdeDiff)]
pub struct State {
    pub counter: u32,
    #[serde_diff(skip)]
    pub cached: Option<String>,
    #[serde_diff(opaque)]
    pub tag: String,
}

#[derive(SerdeDiff, Serialize, Deserialize, PartialEq)]
#[serde_diff(opaque)]
pub struct Opaque(pub u32);
