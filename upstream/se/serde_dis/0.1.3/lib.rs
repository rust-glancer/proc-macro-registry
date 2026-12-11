#[derive(serde_dis::DeserializeWithDiscriminant, serde_dis::SerializeWithDiscriminant)]
#[repr(u16)]
#[serde(rename = "Packet")]
pub enum WirePacket {
    Empty = 0,
    Tuple(u32) = 1,
    Named {
        count: u16,
    } = 2,
    #[serde(other)]
    Unknown = 3,
}

fn assert_serde<T: serde::Serialize + for<'de> serde::Deserialize<'de>>() {}

pub fn verify() {
    assert_serde::<WirePacket>();
}
