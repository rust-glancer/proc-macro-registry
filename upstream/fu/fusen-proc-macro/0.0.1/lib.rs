#[fusen_proc_macro::builder]
pub struct Config {
    pub port: u16,
    pub label: String,
}

pub fn config() -> Config {
    Config::builder().port(80).label("http".into()).build()
}
