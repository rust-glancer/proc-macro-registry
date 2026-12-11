static_toml::static_toml! {
    #[static_toml(root_mod = settings)]
    pub static EXAMPLE = include_toml!("settings.toml");
}

pub fn title() -> &'static str {
    EXAMPLE.title
}
