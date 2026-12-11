#[doc = "Application settings."]
#[derive(passless_config_doc::ConfigDoc)]
pub struct AppConfig {
    #[doc = "Maximum allowed connections."]
    pub limit: u32,
}

pub fn comments(config: &AppConfig) -> String {
    config.to_toml_with_comments()
}
