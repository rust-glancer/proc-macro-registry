#[freezable_trait::freezable]
#[derive(Debug, Clone)]
pub struct Settings {
    #[default("default-theme")]
    pub theme: String,
    pub verbose: bool,
}

pub fn sample() -> Settings {
    Settings::default()
}
