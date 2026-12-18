use bevy::prelude::{Resource, UntypedHandle, World};
use bevy_asset_loader::asset_collection::AssetCollection;

#[derive(AssetCollection, Resource)]
pub struct Assets {
    #[asset(paths("map.bin", "forest.bin"), collection)]
    pub maps: Vec<UntypedHandle>,
}

pub fn load(world: &mut World) -> Vec<UntypedHandle> {
    Assets::load(world)
}

pub fn create(world: &mut World) -> Assets {
    Assets::create(world)
}
