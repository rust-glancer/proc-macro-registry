use casper_event_standard::casper_types::bytesrepr::{Error, FromBytes, ToBytes};
use casper_event_standard::{Event, EventInstance, Schema};

#[derive(Event)]
pub struct Changed {
    pub value: u64,
    pub tag: String,
}

pub fn event_schema() -> Schema {
    Changed::schema()
}

pub fn round_trip(event: &Changed) -> Result<Changed, Error> {
    let bytes = event.to_bytes()?;
    Changed::from_bytes(&bytes).map(|(value, _)| value)
}
