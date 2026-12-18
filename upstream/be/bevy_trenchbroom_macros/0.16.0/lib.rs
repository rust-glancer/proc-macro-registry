use bevy::prelude::*;
use bevy_trenchbroom::prelude::*;

#[derive(FgdType)]
#[number_key]
pub enum Surface {
    Rough = -2,
    Smooth = 3,
}

#[point_class(classname("start_here"))]
pub struct PlayerStart;

#[solid_class(classname("worldspawn"))]
pub struct World;

#[base_class(classname("metadata"))]
pub struct Metadata;

pub fn parse_surface(input: &str) -> bevy_trenchbroom::anyhow::Result<Surface> {
    Surface::fgd_parse(input)
}

pub fn point_class_name() -> &'static str {
    PlayerStart::CLASS_INFO.name
}
