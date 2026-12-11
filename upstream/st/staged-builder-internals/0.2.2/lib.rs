#[staged_builder::staged_builder]
#[builder(inline)]
pub struct Config {
    #[builder(default = 2)]
    pub size: usize,
    #[builder(default, into)]
    pub label: String,
}

pub fn config() -> Config {
    Config::builder().label("example").build()
}
