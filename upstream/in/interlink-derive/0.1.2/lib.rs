use interlink::prelude::{Message, Service};

#[derive(Message)]
#[msg(rtype = "String")]
pub struct Read;

#[derive(Message)]
pub struct Notify;

#[derive(Service)]
pub struct Worker;

#[derive(Message)]
#[msg(rtype = "String")]
pub enum ReadCommand {
    Start,
    Stop,
}
