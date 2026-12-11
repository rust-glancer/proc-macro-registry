use ai_json_template::{AiJsonTemplate, AiJsonTemplateWithJustification};
use ai_json_template_derive::{AiJsonTemplate, AiJsonTemplateWithJustification};
use getset::{Getters, Setters};
use save_load_derive::SaveLoad;
use save_load_traits::{LoadFromFile, SaveToFile};
use serde::{Deserialize, Serialize};
use tracing::trace;

#[derive(
    AiJsonTemplate, AiJsonTemplateWithJustification, SaveLoad, Debug, Clone, Serialize, Deserialize,
)]
pub struct Report {
    #[serde(default)]
    count: u32,
    #[justify(false)]
    title: String,
}

pub fn confidence(value: &JustifiedReport) -> &f64 {
    value.count_confidence()
}
