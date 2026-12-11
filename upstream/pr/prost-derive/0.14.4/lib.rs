use prost::{Enumeration as WireEnum, Message as WireMessage, Oneof as WireChoice};

#[derive(Clone, Copy, Debug, PartialEq, Eq, WireEnum)]
#[repr(i32)]
pub enum Kind {
    Off = 0,
    On = 1,
}

#[derive(Clone, PartialEq, WireMessage)]
#[prost(skip_debug)]
pub struct Packet {
    #[prost(string, optional, tag = "1")]
    pub name: Option<String>,
    #[prost(enumeration(Kind), repeated, tag = "2")]
    pub kinds: Vec<i32>,
    #[prost(enumeration(Kind), tag = "3")]
    pub kind: i32,
    #[prost(oneof = "Value", tags = "4, 5")]
    pub value: Option<Value>,
}

impl std::fmt::Debug for Packet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Packet").finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, WireChoice)]
pub enum Value {
    #[prost(string, tag = "4")]
    Text(String),
    #[prost(uint32, tag = "5")]
    Count(u32),
}

#[derive(Clone, PartialEq, WireMessage)]
#[prost(prost_path = "crate::wire")]
pub struct Empty {}

use prost as wire;

#[derive(Clone, PartialEq, WireMessage)]
pub struct TuplePacket(#[prost(enumeration(Kind), repeated, tag = "1")] pub Vec<i32>);

pub fn use_tuple(mut packet: TuplePacket) {
    packet.push_0(Kind::Off);
    let _: Vec<Kind> = packet.get_0().collect();
}

#[test]
#[allow(deprecated)]
fn callers_can_use_generated_methods_and_traits() {
    fn needs_message<T: prost::Message + Default + std::fmt::Debug>() {}

    needs_message::<Packet>();
    needs_message::<Empty>();
    assert!(Kind::is_valid(i32::from(Kind::Off)));
    assert_eq!(Kind::from_i32(1), Some(Kind::On));
    let _: Result<Kind, prost::UnknownEnumValue> = Kind::try_from(9);

    let mut packet = Packet::default();
    let _: &str = packet.name();
    packet.set_kind(Kind::On);
    let _: Kind = packet.kind();
    packet.push_kinds(Kind::Off);
    let _: Vec<Kind> = packet.kinds().collect();

    let choice = Value::Count(2);
    let mut bytes = Vec::new();
    choice.encode(&mut bytes);
    let _: usize = choice.encoded_len();
}
