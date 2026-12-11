use gloss_hecs::{Bundle, DynamicBundleClone, Query, World};

#[derive(Bundle, DynamicBundleClone)]
pub struct Pair {
    pub value: u32,
    pub flag: bool,
}

#[derive(Bundle)]
pub struct Empty;

#[derive(Query)]
pub struct Borrowed<'world> {
    pub value: &'world u32,
    pub flag: Option<&'world bool>,
}

pub fn read(world: &mut World) -> u32 {
    world.spawn(Pair {
        value: 4,
        flag: true,
    });
    world.spawn(Empty);
    let mut total = 0;
    for (_entity, component) in world.query::<Borrowed<'_>>().iter() {
        total += *component.value;
    }
    total
}
