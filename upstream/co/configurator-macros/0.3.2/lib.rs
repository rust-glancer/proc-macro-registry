toml_configurator::configurator_macros::config_builder! {
    title: String = "App".to_owned(),
    enabled: bool = true,
}

pub fn enabled() -> bool {
    CONFIG.enabled
}
