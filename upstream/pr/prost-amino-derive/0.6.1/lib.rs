extern crate prost_amino;
extern crate prost_amino_derive;

use prost_amino_derive::{Enumeration, Message, Oneof};

#[derive(Message)]
#[amino_name = "registry/Entry"]
pub struct Entry {
    #[prost_amino(int32, tag = "1")]
    pub id: i32,
    #[prost_amino(enumeration = "State", tag = "2")]
    pub state: i32,
}

#[derive(Clone, Copy, Debug, Enumeration)]
pub enum State {
    Initial = 3,
    Done = 7,
}

#[derive(Oneof)]
pub enum NoPayload {}

pub fn encoded_len(entry: &Entry) -> usize {
    prost_amino::Message::encoded_len(entry)
}
