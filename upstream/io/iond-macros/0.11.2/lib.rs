#[derive(serde::Deserialize, serde::Serialize, iond::queue::Message)]
pub struct Input {
    pub count: u32,
}
