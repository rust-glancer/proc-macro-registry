use bevy_gizmos::config::GizmoConfigGroup;
use bevy_reflect::Reflect;

#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct DebugDraw {
    pub enabled: bool,
}

pub fn default_group<T: GizmoConfigGroup>() -> T {
    T::default()
}
