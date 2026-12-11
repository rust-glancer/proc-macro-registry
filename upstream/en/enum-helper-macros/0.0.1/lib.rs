use enum_helper_macros::{AllVariantsSerdeRenames, VariantName};
use serde::Deserialize;

#[derive(AllVariantsSerdeRenames, VariantName, Deserialize)]
pub enum State {
    #[serde(rename = "ready", alias = "started")]
    Ready,
    #[serde(rename = "error-state")]
    Error(u16),
}

pub fn get_names(value: &State) -> (Vec<String>, &str) {
    (State::all_variants_serde_renames(), value.variant_name())
}
