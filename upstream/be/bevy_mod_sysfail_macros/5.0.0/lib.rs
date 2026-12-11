use bevy_ecs::prelude::{IntoSystem, World};
use bevy_mod_sysfail::prelude::{exclusive_sysfail, sysfail, Ignore};

#[sysfail]
pub fn default_handler() {
    let _: u64 = "42".parse()?;
}

#[sysfail(Ignore)]
pub fn discard_error() {
    let _: u64 = "42".parse()?;
}

#[exclusive_sysfail(Ignore)]
pub fn exclusive(world: &mut World) {
    let _: u64 = "42".parse()?;
    let _ = world.entities();
}

pub fn systems() {
    let _ = IntoSystem::into_system(default_handler);
    let _ = IntoSystem::into_system(discard_error);
    let _ = IntoSystem::into_system(exclusive);
}
