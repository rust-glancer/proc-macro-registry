use cdds_derive::{Topic, TopicFixedSize};
use cyclonedds_rs::{
    cdr, DDSError, DdsListener, DdsParticipant, DdsQos, DdsTopic, SampleBuffer, TopicType,
};
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize, Serialize, Topic)]
pub struct Message {
    #[topic_key]
    pub id: String,
    pub payload: u32,
}

#[derive(Default, Deserialize, Serialize, TopicFixedSize)]
pub struct Counter {
    #[topic_key]
    pub id: u16,
    pub value: u32,
}

pub fn sample_count(len: usize) -> SampleBuffer<Counter> {
    Counter::create_sample_buffer(len)
}
