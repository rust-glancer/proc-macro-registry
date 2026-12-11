use serde_derive_state::{DeserializeState, SerializeState};
use serde_state::de::{DeserializeState as _, Deserializer};
use serde_state::ser::{SerializeState as _, Serializer};

pub struct Session;

#[derive(SerializeState, DeserializeState)]
#[serde(serialize_state = "Session", deserialize_state = "Session")]
pub struct Record {
    pub id: u32,
}

pub fn write<S: Serializer>(
    value: &Record,
    serializer: S,
    state: &Session,
) -> Result<S::Ok, S::Error> {
    value.serialize_state(serializer, state)
}

pub fn read<'de, D: Deserializer<'de>>(
    state: &mut Session,
    deserializer: D,
) -> Result<Record, D::Error> {
    Record::deserialize_state(state, deserializer)
}
