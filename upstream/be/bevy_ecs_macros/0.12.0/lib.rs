use bevy_ecs::{
    component::{Component, SparseStorage},
    event::Event,
    schedule::{ScheduleLabel, SystemSet},
    system::Resource,
};

#[derive(Component)]
#[component(storage = "SparseSet")]
pub struct Position;

#[derive(Resource)]
pub struct Settings;

#[derive(Event, Component)]
pub struct Click;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, ScheduleLabel)]
pub struct Step;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, SystemSet)]
pub enum Pass {
    Update,
    Render,
}

pub fn check() {
    fn sparse<T: Component<Storage = SparseStorage>>() {}
    fn resource<T: Resource>() {}
    fn event<T: Event + Component>() {}
    sparse::<Position>();
    resource::<Settings>();
    event::<Click>();
    let _: Box<dyn ScheduleLabel> = Step.dyn_clone();
    let _: Box<dyn SystemSet> = Pass::Update.dyn_clone();
}
