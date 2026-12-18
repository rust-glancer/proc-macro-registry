use holochain_serialized_bytes::prelude::{SerializedBytes, SerializedBytesError};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, SerializedBytes)]
pub enum Event {
    Closed,
    Data(u32),
}

pub fn conversions(event: Event) -> Result<Event, SerializedBytesError> {
    let _: SerializedBytes = (&event).try_into()?;
    let bytes: SerializedBytes = event.try_into()?;
    bytes.try_into()
}
