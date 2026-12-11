use bevy::ecs::system::{EntityCommand, SystemId};
use bevy::prelude::{Component, Entity, IntoSystem, World};
use sickle_ui::prelude::{DefaultTheme, UiContext};
use std::marker::PhantomData;

#[derive(Component, sickle_ui::UiContext, sickle_ui::DefaultTheme)]
pub struct Card;

#[derive(Component, sickle_ui::EventHandler)]
pub struct OnPress {
    system_id: SystemId,
    pub active: bool,
}

pub fn setup(world: &mut World, entity: Entity) {
    OnPressHandler::from(|| {}).apply(entity, world);
}
