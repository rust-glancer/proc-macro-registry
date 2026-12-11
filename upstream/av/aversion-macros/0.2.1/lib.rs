#[derive(serde::Deserialize, aversion::Versioned, aversion::UpgradeLatest)]
pub struct RecordV1 {
    pub value: u32,
}

pub type Record = RecordV1;

aversion::assign_message_ids!(Record: 100);

#[derive(aversion::GroupDeserialize)]
pub enum Group {
    Record(Record),
}
