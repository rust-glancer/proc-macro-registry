use concerto_ecs::{Component, Event, Resource};

#[derive(Component)]
pub struct Position(pub f32, pub f32);

#[derive(Resource)]
pub struct Settings;

#[derive(Event)]
pub struct Opened;
