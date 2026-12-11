use build_it::Builder;

#[derive(Default, Builder)]
pub struct Settings {
    #[build_it(into)]
    name: Option<String>,
    count: std::option::Option<u32>,
    #[build_it(skip)]
    enabled: bool,
}

pub fn settings() -> Settings {
    Settings::default().name("settings").count(2)
}
