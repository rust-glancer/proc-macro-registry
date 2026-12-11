use gix_macros::{discard, keep, momo, sync, unstable, unstable_fields};

mod inner {
    pub fn open() -> usize {
        2
    }

    pub fn take(value: usize) -> usize {
        value
    }
}

#[keep]
pub fn kept() -> usize {
    1
}

#[discard]
pub fn discarded() -> NonexistentType {}

#[momo]
pub fn count(value: impl AsRef<str>) -> usize {
    value.as_ref().len()
}

#[sync]
pub async fn snapshot() -> usize {
    let value = inner::open().await;
    inner::take(value).await
}

#[unstable(since = "2026-10-02", reason = "still evolving")]
pub fn revision() -> usize {
    3
}

#[unstable_fields]
pub struct Packet {
    pub stable: String,
    #[unstable(since = "2026-10-02")]
    pub gated: u32,
}

pub fn within_crate(packet: &Packet) -> (usize, u32) {
    (revision(), packet.gated)
}

pub struct Client;

impl Client {
    pub fn read(&self, value: u32) -> u32 {
        value
    }
}

#[sync]
pub async fn read(client: Client) -> u32 {
    client.read(1).await
}
