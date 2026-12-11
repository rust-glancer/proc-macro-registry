#[derive(bauer::Builder)]
pub struct Settings {
    pub port: Option<u16>,
    pub host: Option<String>,
}

pub fn example() -> Settings {
    Settings::builder().port(80).build()
}

#[derive(bauer::Builder)]
pub struct Connection {
    pub port: u16,
    pub host: Option<String>,
}

pub fn connection() -> Result<Connection, ConnectionBuildError> {
    Connection::builder().port(80).build()
}
