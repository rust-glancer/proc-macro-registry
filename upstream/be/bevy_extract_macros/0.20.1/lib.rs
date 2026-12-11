use bevy_app::AppLabel;
use bevy_ecs::prelude::{Component, Resource, With};
use bevy_extract::extract_component::ExtractComponent;
use bevy_extract::extract_resource::ExtractResource;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, AppLabel)]
pub struct RenderApp;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, AppLabel)]
pub struct PreviewApp;

#[derive(Component)]
pub struct Visible;

#[derive(Component, Clone, ExtractComponent)]
#[extract_app(RenderApp, PreviewApp)]
#[extract_component_filter(With<Visible>)]
#[extract_component_sync_target((Self, Visible))]
pub struct SpriteState(pub u32);

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct FrameTime(pub f64);
