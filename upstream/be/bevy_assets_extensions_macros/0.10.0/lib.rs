use bevy::prelude::*;
use bevy_assets_extensions::{
    assets::text::Text,
    prelude::{AssetLoaderManager, StaticAssetsBundle, asset_loader_manager},
};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Mode {
    #[default]
    Loading,
    Ready,
}

#[derive(Resource)]
#[asset_loader_manager(Mode: from Loading to Ready)]
pub struct LoaderManager {}

#[derive(Asset, TypePath, StaticAssetsBundle)]
#[static_assets_bundle(extensions = ["scene.assets.ron"])]
pub struct Files {
    #[asset(key = "document")]
    pub document: Handle<Text>,
}

pub fn register(app: &mut App) {
    app.init_resource::<LoaderManager>();
    app.init_asset::<Files>();
    app.init_asset_loader::<FilesLoader>();
}
