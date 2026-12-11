#[derive(serdev::Serialize, serdev::Deserialize)]
pub struct Data {
    #[serde(rename = "key")]
    pub id: u8,
}
