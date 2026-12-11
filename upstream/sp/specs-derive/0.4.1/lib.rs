use serde::{Deserialize, Serialize};
use specs::error::NoError;
use specs::saveload::{ConvertSaveload, Marker};
use specs::{Component, DenseVecStorage, Entity, VecStorage};

#[derive(Component)]
pub struct Counter(pub u32);

#[derive(Component)]
#[storage(VecStorage)]
pub struct Gauge(pub u32);

#[derive(ConvertSaveload)]
pub struct Scene {
    pub target: Entity,
    pub weight: u32,
}

pub fn serialize<M>(
    scene: &Scene,
    ids: impl FnMut(Entity) -> Option<M>,
) -> Result<SceneSaveloadData<M>, NoError>
where
    M: Marker,
{
    scene.convert_into(ids)
}
