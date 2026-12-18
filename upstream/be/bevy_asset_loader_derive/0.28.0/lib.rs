use bevy::prelude::{Asset, Handle, Resource, TypePath};
use bevy_asset_loader::asset_collection::AssetCollection;

#[derive(Asset, TypePath)]
pub struct MapAsset;

#[derive(AssetCollection, Resource)]
pub struct Assets {
    #[asset(path = "map.bin")]
    pub map: Handle<MapAsset>,
}

pub fn map(assets: &Assets) -> &Handle<MapAsset> {
    Assets::map.get(assets)
}
