use xancode::Codec;

#[derive(Codec)]
pub struct Header {
    pub count: u32,
    pub ready: bool,
    pub message: String,
}

pub fn round_trip(value: &Header) -> Result<Header, Box<dyn std::error::Error>> {
    Header::decode(&value.encode())
}
