use json_bourne::{FromJson, ToJson};

#[derive(FromJson, ToJson)]
#[bourne(deny_unknown_fields = false)]
pub struct Packet {
    #[bourne(rename = "data", default)]
    pub entries: Vec<u32>,
    #[bourne(skip_if_none)]
    pub len: Option<u32>,
    #[bourne(skip)]
    pub stamp: u32,
}

#[derive(FromJson, ToJson)]
pub enum Mode {
    Run,
    #[bourne(rename = "halt")]
    Stop,
}

pub fn round_trip(input: &str) -> Result<String, json_bourne::Error> {
    json_bourne::to_string(&json_bourne::parse_str::<Packet>(input)?)
}
