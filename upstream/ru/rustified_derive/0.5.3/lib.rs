use rustified::endpoint::Endpoint;

#[derive(rustified_derive::Endpoint)]
#[endpoint(path = "/health")]
pub struct Health;

#[derive(rustified_derive::Endpoint)]
#[endpoint(path = "/echo", method = "POST", response = "String")]
pub struct Echo {
    #[endpoint(raw)]
    pub payload: Vec<u8>,
}

pub fn path() -> String {
    Health.path()
}
