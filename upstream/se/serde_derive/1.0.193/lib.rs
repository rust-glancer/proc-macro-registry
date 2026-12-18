use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod codec {
    use super::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(v: &u32, s: S) -> Result<S::Ok, S::Error> {
        v.serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
        u32::deserialize(d)
    }

    pub fn empty(value: &u32) -> bool {
        *value == 0
    }

    pub fn zero() -> u32 {
        0
    }
}

#[derive(Serialize, Deserialize)]
pub struct Packet {
    #[serde(rename = "wire", with = "codec")]
    pub value: u32,
}

#[derive(Serialize, Deserialize)]
pub struct Direct {
    #[serde(
        serialize_with = "codec::serialize",
        deserialize_with = "codec::deserialize",
        default = "codec::zero",
        skip_serializing_if = "codec::empty"
    )]
    pub value: u32,
}

#[test]
fn callers_can_use_the_serde_traits() {
    fn has_traits<T: serde::Serialize + serde::de::DeserializeOwned>() {}
    has_traits::<Packet>();
    has_traits::<Direct>();
}

#[derive(Deserialize)]
pub struct BorrowedWire<'a> {
    pub text: Option<&'a str>,
}

#[derive(Deserialize)]
pub struct StaticWire {
    pub text: &'static str,
}

#[derive(Deserialize)]
pub struct ConstWire<const N: usize> {
    pub text: String,
}

fn deserialize_wire<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BorrowedWire<'de>, D::Error> {
    BorrowedWire::deserialize(deserializer)
}

fn deserialize_static<D: Deserializer<'static>>(deserializer: D) -> Result<StaticWire, D::Error> {
    StaticWire::deserialize(deserializer)
}

fn deserialize_const<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ConstWire<3>, D::Error> {
    ConstWire::<3>::deserialize(deserializer)
}
