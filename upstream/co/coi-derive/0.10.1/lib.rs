use std::sync::Arc;

use coi::{Inject, Provide};

#[derive(Inject)]
#[coi(provides pub Entry with Entry)]
pub struct Entry;

#[derive(Provide)]
#[coi(provides Entry with Entry)]
pub struct Factory;

pub fn explicit(container: &coi::Container) -> coi::Result<Arc<Entry>> {
    Factory.provide(container)
}

pub fn generated(container: &coi::Container) -> coi::Result<Arc<Entry>> {
    EntryProvider.provide(container)
}
