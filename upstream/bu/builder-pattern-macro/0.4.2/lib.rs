use builder_pattern::Builder;

#[derive(Builder)]
pub struct Settings {
    #[public]
    #[into]
    pub host: String,
}

pub fn local() -> Settings {
    Settings::new().host("localhost").build()
}
