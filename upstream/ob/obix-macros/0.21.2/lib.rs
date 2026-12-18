use obix::{EphemeralEvent, EphemeralEventType};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Recorded(u64);

impl EphemeralEvent for Recorded {
    const EVENT_TYPE: EphemeralEventType = EphemeralEventType::new("demo.recorded");
}

#[derive(serde::Serialize, serde::Deserialize, obix::OutboxEvent)]
pub enum Outbox {
    Recorded(Recorded),
    Other,
}

#[derive(obix::EphemeralSelection)]
pub enum Selection {
    Recorded(Recorded),
}
