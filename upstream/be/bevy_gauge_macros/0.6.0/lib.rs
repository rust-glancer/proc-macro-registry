use bevy::prelude::Component;
use bevy_gauge::{AttributeComponent, AttributeResolvable, define_tags};

define_tags!(Damage, fire, ranged { bow, staff });

#[derive(Component, Default, AttributeComponent)]
pub struct Stats {
    #[read("stats.hp", Damage::FIRE)]
    #[init_to]
    pub hp: u16,
    #[write("stats.alive")]
    pub alive: bool,
    #[init_from("stats.energy")]
    pub energy: f32,
}

#[derive(AttributeResolvable)]
pub struct Simple {
    pub value: f64,
    #[skip]
    pub cached: u32,
}

pub fn masks(resolver: &mut bevy_gauge::tags::TagResolver) {
    Damage::register(resolver);
}
