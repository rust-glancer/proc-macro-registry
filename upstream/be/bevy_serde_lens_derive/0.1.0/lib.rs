use bevy::{ecs::component::Component, reflect::TypePath};
use bevy_serde_lens::BevyObject;
use serde::{Deserialize, Serialize};

#[derive(Component, Serialize, Deserialize, TypePath)]
pub struct Position(u16);

#[derive(BevyObject)]
#[bevy_object(query, rename = "scene")]
pub struct Scene {
    pub value: Position,
}

pub fn check() -> &'static str {
    Scene::name()
}
