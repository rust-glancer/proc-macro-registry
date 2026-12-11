use ockam_core::{Decodable, Encodable, Encoded, Message, Result, TryClone};
use ockam_node::database::Migrator;

#[derive(Message)]
pub struct Packet(pub Vec<u8>);

impl Encodable for Packet {
    fn encode(self) -> Result<Encoded> {
        Ok(self.0)
    }
}

impl Decodable for Packet {
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(bytes.to_vec()))
    }
}

#[derive(TryClone)]
#[try_clone(crate = "ockam_core")]
pub struct Options {
    pub name: String,
}

#[allow(dead_code)]
#[ockam::node]
async fn main(ctx: ockam::Context) -> ockam::Result<()> {
    drop(ctx);
    Ok(())
}

#[cfg(test)]
#[ockam::test(timeout = 1000)]
async fn finishes(_ctx: &mut ockam::Context) -> ockam::Result<()> {
    Ok(())
}

pub fn migration() -> Result<Migrator> {
    ockam_macros::migrate!("migrations")
}
