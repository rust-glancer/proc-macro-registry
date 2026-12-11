use macroni_n_cheese::{Builder, BuilderLite, Construct, DocDisplay, extends};

#[derive(Builder, BuilderLite, Construct)]
pub struct Config {
    pub count: u32,
    #[builder(skip)]
    pub cached: bool,
}

#[derive(DocDisplay)]
/// Tagged
pub struct Tagged;

#[extends(Config)]
pub fn value(&self) -> u32 {
    self.count
}

pub fn configure() -> Result<Config, String> {
    let config = Config::builder().count(1).cached(false).build()?;
    Ok(config.with_count(Config::new(2, true).value()))
}

pub mod entry {
    #[macroni_n_cheese::main]
    pub fn start() {}
}

pub mod error_handling {
    #[macroni_n_cheese::eyre]
    pub fn main() {}
}

#[derive(macroni_n_cheese::BuilderLite)]
pub struct Labeled {
    #[builder(rename = "label")]
    pub title: String,
    prefix: u32,
}

pub fn label(config: Labeled, title: String) -> Labeled {
    config.label(title).with_prefix(7)
}
