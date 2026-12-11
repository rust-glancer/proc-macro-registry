use bevy_ecs::prelude::Component;
use bevy_scene::prelude::{Scene, SceneComponent, SceneList, bsn, bsn_list};

#[derive(Clone, Component, Default)]
pub struct Marker;

#[derive(Clone, Default, SceneComponent)]
pub struct Player;

impl Player {
    fn scene() -> impl Scene {
        bsn! { ~{Marker} }
    }
}

pub fn build_players() -> impl SceneList {
    bsn_list! { ~{Marker} -- ~{Marker} }
}

pub fn build_single_player() -> impl SceneList {
    bsn_list! { ~{Marker} }
}

#[derive(Clone, Default, SceneComponent)]
#[scene(build_configured(Props))]
pub struct Configured;

#[derive(Clone, Default, SceneComponent)]
#[scene("levels/marker.bsn")]
pub struct FromAsset;

#[derive(Default)]
pub struct Props {
    pub marker: Marker,
}

fn build_configured(props: Props) -> impl Scene {
    bsn! { ~{props.marker} }
}
