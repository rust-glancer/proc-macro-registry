use bevy::prelude::*;
use bevy_auto_plugin::prelude::*;

#[derive(AutoPlugin)]
#[auto_plugin(impl_plugin_trait)]
pub struct ExamplePlugin;

#[auto_component(plugin = ExamplePlugin, derive(Debug, Default))]
pub struct Actor;

#[auto_resource(plugin = ExamplePlugin, derive(Default), init)]
pub struct State;

#[auto_message(plugin = ExamplePlugin, derive)]
pub struct Ping(pub u32);

#[auto_event(plugin = ExamplePlugin, derive)]
pub struct Activated;

pub fn add_plugin(app: &mut App) {
    app.add_plugins(ExamplePlugin);
}
