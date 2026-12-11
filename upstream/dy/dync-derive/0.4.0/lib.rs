use dync_derive::{dync_mod, dync_trait};

#[dync_trait]
pub trait Event {}
impl Event for u32 {}

#[dync_mod]
pub mod records {
    pub trait Storable {}
}

impl records::Storable for String {}

pub fn event_vtable() -> EventVTable {
    <EventVTable as dync::VTable<u32>>::build_vtable()
}
