#[read_only_derive::embed]
pub struct Config {
    #[readonly]
    host: String,
    pub port: u16,
}

impl Config {
    pub fn new(host: String, port: u16) -> Self {
        Self {
            read_only: ReadOnlyConfig { host },
            port,
        }
    }
}
