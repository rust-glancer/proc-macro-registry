use bevy_ecs::{
    bundle::{Bundle, DynamicBundle},
    component::{Component, Components, StorageType},
    event::Event,
    schedule::{ScheduleLabel, SystemSet},
    system::Resource,
};

#[derive(Component)]
pub struct Pos(pub i32);

#[derive(Component)]
#[component(storage = "SparseSet")]
pub struct Selected;

#[derive(Bundle)]
pub struct Sprite {
    pub pos: Pos,
    pub selected: Selected,
    #[bundle(ignore)]
    pub key: String,
}

#[derive(Bundle)]
pub struct Player(pub Pos, pub Selected);

pub fn visit(components: &Components, player: Player) {
    Sprite::get_component_ids(components, &mut |_| {});
    player.get_components(&mut |_, _| {});
}

#[derive(Event)]
pub enum Action {
    Select,
    Cancel,
}

#[derive(Resource)]
pub struct Config<T>(pub T);

#[derive(Clone, Debug, Eq, Hash, PartialEq, ScheduleLabel)]
pub struct Render;

#[derive(Clone, Debug, Eq, Hash, PartialEq, SystemSet)]
pub enum Phase {
    Draw,
    Flush,
}

pub fn inspect() {
    fn resource<T: Resource>() {}
    fn event_component<T: Event + Component>() {}

    event_component::<Action>();
    resource::<Config<bool>>();
    let _: StorageType = Pos::STORAGE_TYPE;
    let _: StorageType = Selected::STORAGE_TYPE;
    let _: StorageType = Action::STORAGE_TYPE;
    let _: Box<dyn ScheduleLabel> = Render.dyn_clone();
    let _: Box<dyn SystemSet> = Phase::Draw.dyn_clone();
}
