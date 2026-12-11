#![allow(dead_code)]

use shred::{Read, SystemData, World, Write};

#[derive(SystemData)]
pub struct Resources<'w> {
    input: Read<'w, u32>,
    output: Write<'w, u64>,
}

#[derive(SystemData)]
pub struct Tuple<'w>(Read<'w, u32>);

pub fn fetch(world: &World) -> Resources<'_> {
    Resources::fetch(world)
}

#[derive(SystemData)]
pub struct Generic<'w, R>
where
    R: Default + Send + Sync + 'static,
{
    resource: Read<'w, R>,
}

pub fn fetch_generic(world: &World) -> Generic<'_, u64> {
    Generic::fetch(world)
}
