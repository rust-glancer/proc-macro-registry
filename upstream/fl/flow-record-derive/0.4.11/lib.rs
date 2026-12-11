use flow_record::{derive::FlowRecord, prelude::FlowRecord};

#[derive(FlowRecord)]
#[flow_record(version = 1, source = "demo", classification = "file")]
pub struct Event {
    pub label: String,
    pub size: u32,
}

pub fn descriptor_hash() -> u32 {
    Event::descriptor_hash()
}
