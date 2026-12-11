use prototk_derive::Message;

#[derive(Debug, Default, Message)]
pub struct Event {
    #[prototk(1, uint64)]
    pub sequence: u64,
}

#[derive(Debug, Default, Message)]
pub struct Batch {
    #[prototk(1, message)]
    pub events: Vec<Event>,
}

#[derive(Debug, Default, Message)]
pub struct Text<'a> {
    #[prototk(7, string)]
    pub value: &'a str,
}

pub fn byte_count(batch: &Batch) -> usize {
    buffertk::Packable::pack_sz(batch)
}
