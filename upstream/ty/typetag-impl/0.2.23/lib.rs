use serde::{Deserialize, Serialize};

pub const NAME: &str = "packet";

#[typetag::serde(tag = "kind", content = "data")]
pub trait Message: Send + Sync {
    fn id(&self) -> u64;
}

#[derive(Serialize, Deserialize)]
pub struct Packet(pub u64);

#[typetag::serde(name = NAME)]
impl Message for Packet {
    fn id(&self) -> u64 {
        self.0
    }
}

#[typetag::serialize]
pub trait Encode {}

#[typetag::deserialize]
pub trait Decode {}

fn serialization<T: Serialize + ?Sized>() {}
fn deserialization<T: for<'de> Deserialize<'de>>() {}

const _: fn() = serialization::<dyn Message + Send + Sync>;
const _: fn() = deserialization::<Box<dyn Message>>;
const _: fn() = deserialization::<Box<dyn Message + Send + Sync>>;
const _: fn() = serialization::<dyn Encode>;
const _: fn() = deserialization::<Box<dyn Decode>>;

#[typetag::serde(tag = "type", content = "data", deny_unknown_fields)]
pub trait CustomValue: std::fmt::Debug + Send + Sync + std::any::Any {
    fn id(&self) -> u64;
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Value(u64);

#[typetag::serde]
impl CustomValue for Value {
    fn id(&self) -> u64 {
        self.0
    }
}

#[derive(Serialize)]
pub struct Data<T>(pub T);

#[typetag::serialize]
impl<T: Serialize> Encode for Data<T> {}

#[typetag::deserialize]
impl Decode for Packet {}

pub fn tag(value: &dyn CustomValue) -> &'static str {
    value.typetag_name()
}

const _: fn() = deserialization::<Box<dyn CustomValue + Send + Sync>>;
