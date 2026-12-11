const fn default_limit() -> u16 {
    10
}

#[toml_cfg::toml_config]
struct Config {
    #[default(default_limit())]
    limit: u16,
    #[default("node")]
    name: &'static str,
}

pub fn configured() -> (u16, &'static str) {
    (CONFIG.limit, CONFIG.name)
}
