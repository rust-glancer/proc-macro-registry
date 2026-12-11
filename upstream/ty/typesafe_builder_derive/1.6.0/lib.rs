use typesafe_builder::{_TypesafeBuilderEmpty, _TypesafeBuilderFilled, Builder};

#[derive(Builder)]
pub struct Settings {
    #[builder(required)]
    pub port: u16,
    #[builder(required)]
    pub host: String,
}

pub fn check() -> Settings {
    SettingsBuilder::new()
        .with_port(5432)
        .with_host("localhost".to_owned())
        .build()
}
