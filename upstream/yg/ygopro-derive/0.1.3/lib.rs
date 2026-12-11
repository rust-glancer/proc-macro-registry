use ygopro_derive::{Attachment, Message};

#[derive(Attachment)]
pub struct Counter {
    pub hits: u32,
}

#[derive(Debug, Message)]
#[message(custom, flag = 17)]
pub struct Payload;
