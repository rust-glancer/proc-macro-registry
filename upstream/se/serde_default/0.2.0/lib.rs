use serde_default::DefaultFromSerde as FieldDefaults;

#[derive(FieldDefaults)]
pub struct Settings<T> {
    #[serde(default = "default_port")]
    port: u16,
    #[serde(default)]
    value: T,
}

fn default_port() -> u16 {
    8080
}

#[derive(FieldDefaults)]
pub struct Labels<'a, T, U: std::fmt::Debug>(#[serde(default)] T, U, &'a str);

#[test]
fn serde_defaults_are_used_for_named_and_tuple_fields() {
    let config = Settings::<String>::default();
    assert_eq!(config.port, 8080);
    assert_eq!(config.value, "");
    let labels = Labels::<u16, bool>::default();
    assert_eq!((labels.0, labels.1, labels.2), (0, false, ""));
}
