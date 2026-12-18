use bevy_ecs::{component::Component, query::With, resource::Resource};
use bevy_render::{
    extract_component::ExtractComponent, extract_resource::ExtractResource,
    sync_component::SyncComponent,
};

#[derive(Resource, Clone, ExtractResource)]
pub struct Settings {
    pub enabled: bool,
}

#[derive(Component)]
pub struct Visible;

#[derive(Component)]
pub struct Cleanup;

#[derive(Component, Clone, ExtractComponent)]
#[extract_component_filter(With<Visible>)]
#[extract_component_sync_target((Self, Cleanup))]
pub struct RenderRow;

pub fn copy_settings(settings: &Settings) -> Settings {
    Settings::extract_resource(settings)
}

fn verify_component<
    T: ExtractComponent<QueryFilter = With<Visible>> + SyncComponent<Target = (RenderRow, Cleanup)>,
>() {
}

const _: fn() = verify_component::<RenderRow>;
