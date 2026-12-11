use es_entity::{ConstraintRejection, EsEvent, EsSnapshot, es_event_context};
use serde::{Deserialize, Serialize};

#[derive(EsEvent, Debug, Deserialize, Serialize)]
#[es_event(id = "i64", event_context = false)]
pub enum ExampleEvent {
    Initialized { id: i64 },
}

#[derive(EsSnapshot, Clone, Debug, Deserialize, Serialize)]
#[es_snapshot(version = 1)]
pub struct Snapshot {
    pub count: u32,
}

pub struct ConflictData {
    pub diagnostics: es_entity::ConstraintDiagnostics,
}

#[derive(ConstraintRejection)]
pub enum Conflict {
    Key(ConflictData),
}

#[es_event_context(count)]
pub fn observe(count: u32) -> u32 {
    count
}

#[derive(es_entity::EsEntity)]
pub struct Example {
    pub id: i64,
    events: es_entity::EntityEvents<ExampleEvent>,
}

pub struct NewExample;

impl es_entity::IntoEvents<ExampleEvent> for NewExample {
    type IdSource = es_entity::FromRepo;

    fn into_events(
        self,
        builder: es_entity::EntityEventsBuilder<ExampleEvent, Self::IdSource>,
    ) -> es_entity::EntityEvents<ExampleEvent> {
        let id = builder.id();
        builder.initial_events([ExampleEvent::Initialized { id }])
    }
}

impl es_entity::TryFromEvents<ExampleEvent> for Example {
    fn try_from_events(
        events: es_entity::EntityEvents<ExampleEvent>,
    ) -> Result<Self, es_entity::EntityHydrationError> {
        Ok(Self {
            id: *events.id(),
            events,
        })
    }
}
