#[derive(lunaris_derive::Component)]
pub struct State;

#[derive(lunaris_derive::Resource)]
pub struct Resources;

#[derive(lunaris_derive::Event)]
pub struct Started;

pub fn component() -> lunaris_ecs::bevy_ecs::component::StorageType {
    <State as lunaris_ecs::bevy_ecs::component::Component>::STORAGE_TYPE
}
