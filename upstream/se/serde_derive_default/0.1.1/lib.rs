//! Serde field defaults also apply when callers use the Default trait.

#[derive(serde::Deserialize, serde_derive_default::Default)]
pub struct Options {
    #[serde(default = "default_timeout")]
    pub timeout: u32,
    pub label: String,
}

fn default_timeout() -> u32 {
    30
}

#[test]
fn default_uses_the_configured_initializer() {
    let options = Options::default();
    assert_eq!(options.timeout, 30);
    assert!(options.label.is_empty());
}
