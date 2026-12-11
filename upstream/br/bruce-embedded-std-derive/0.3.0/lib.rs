use bruce_embedded_std::config::{ConfigSpec, ConfigSpecValue, FeatureConfig, TypedValue};

#[derive(FeatureConfig)]
#[config(label = "Timer")]
pub struct Timer {
    #[config(label = "Enabled")]
    pub enabled: bool,
    #[config(min = 1, max = 60)]
    pub timeout: i32,
}
