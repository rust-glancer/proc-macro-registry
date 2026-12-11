use hecs::{Bundle, DynamicBundleClone, Query, World};

#[derive(Bundle, DynamicBundleClone)]
pub struct Parts(u32, String);

#[derive(Query)]
pub struct Position<'world> {
    pub position: &'world i32,
    pub visible: &'world mut bool,
}

pub fn introduce(world: &mut World, parts: Parts) -> hecs::Entity {
    world.spawn(parts)
}

pub fn visible(world: &mut World) -> usize {
    world.query_mut::<Position>().into_iter().count()
}
