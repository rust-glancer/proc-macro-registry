use protobuf_convert::ProtobufConvert;
use serde::{Deserialize as _, Serialize as _};

pub trait ProtobufConvert: Sized {
    type ProtoStruct;

    fn to_pb(&self) -> Self::ProtoStruct;
    fn from_pb(value: Self::ProtoStruct) -> anyhow::Result<Self>;
}

impl ProtobufConvert for u32 {
    type ProtoStruct = u32;

    fn to_pb(&self) -> Self::ProtoStruct {
        *self
    }

    fn from_pb(value: Self::ProtoStruct) -> anyhow::Result<Self> {
        Ok(value)
    }
}

#[derive(Default)]
pub struct Wire {
    id: u32,
}

impl Wire {
    fn id(&self) -> u32 {
        self.id
    }

    fn set_id(&mut self, value: u32) {
        self.id = value;
    }

    fn write_to_bytes(&self) -> anyhow::Result<Vec<u8>> {
        Ok(self.id.to_be_bytes().to_vec())
    }

    fn parse_from_bytes(bytes: &[u8]) -> anyhow::Result<Self> {
        Ok(Self {
            id: u32::from_be_bytes(bytes.try_into()?),
        })
    }
}

#[derive(ProtobufConvert)]
#[protobuf_convert(source = "Wire", serde_pb_convert)]
pub struct Entry {
    pub id: u32,
    #[protobuf_convert(skip)]
    pub reloaded: bool,
}
