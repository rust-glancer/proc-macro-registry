use const_typed_builder::Builder;

#[derive(Builder)]
pub struct Settings {
    pub port: u16,
    pub host: String,
}

pub fn check() -> Settings {
    Settings::builder()
        .port(5432)
        .host("localhost".to_owned())
        .build()
}
