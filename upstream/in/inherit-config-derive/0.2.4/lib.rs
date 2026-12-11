use inherit_config::{ConfigLayer, InheritConfig};

#[derive(InheritConfig)]
pub struct Settings {
    #[config(default = 80)]
    pub port: u16,
    #[config(default_t = String::new())]
    pub host: String,
}

pub fn check(parent: &PartialSettings) -> Settings {
    let mut partial = PartialSettings::default();
    partial.inherit_from(parent);
    partial.build()
}
