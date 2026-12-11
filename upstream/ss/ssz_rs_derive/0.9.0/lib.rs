use ssz_rs::prelude::*;

#[derive(Default, SimpleSerialize)]
pub struct Header {
    pub id: u64,
    pub flag: bool,
}

#[derive(Default, SimpleSerialize)]
pub struct Count(pub u64);

#[derive(Default, SimpleSerialize)]
pub enum Reply {
    #[default]
    None,
    Count(Count),
}

pub fn serialize_reply(reply: &Reply) -> Result<Vec<u8>, SerializeError> {
    let mut buffer = Vec::new();
    reply.serialize(&mut buffer)?;
    Ok(buffer)
}

pub fn root(header: &mut Header) -> Result<Node, MerkleizationError> {
    header.hash_tree_root()
}
