#[toml_pretty_deser::tpd(root, no_verify)]
pub struct Config {
    pub port: u16,
    pub label: String,
}
