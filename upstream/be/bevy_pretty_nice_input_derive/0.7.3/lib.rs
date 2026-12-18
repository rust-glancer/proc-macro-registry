use bevy::prelude::*;
use bevy_pretty_nice_input::prelude::*;

#[derive(Action)]
pub struct Walk;

#[derive(Component, TryFromActionData)]
#[action_data(Axis2D)]
pub struct Motion(Vec2);

pub fn walk() {
    let _ = input!(Walk, Axis2D[binding2d::wasd()]);
}
