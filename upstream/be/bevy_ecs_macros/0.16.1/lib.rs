use bevy_ecs::{
    component::{Component, ComponentCloneBehavior, Immutable, Mutable, StorageType},
    entity::Entity,
    event::{EntityEvent, Event},
    lifecycle::HookContext,
    message::Message,
    resource::Resource,
    schedule::{ScheduleLabel, SystemSet},
    system::{Local, ReadOnlySystemParam, Res, SystemParam},
    world::DeferredWorld,
};

#[derive(Component, Default)]
pub struct Pos(pub i32);

pub fn selected(_world: DeferredWorld, _ctx: HookContext) {}

#[derive(Component)]
#[component(storage = "SparseSet", immutable, on_add = selected)]
#[require(Pos)]
pub struct Selected;

#[derive(Resource)]
pub struct Config<T>(pub T);

#[derive(Event)]
pub struct Click;

#[derive(EntityEvent)]
#[entity_event(propagate, auto_propagate)]
pub struct Hit {
    #[event_target]
    pub target: Entity,
    pub damage: u16,
}

pub fn redirect(hit: &mut Hit, next: Entity) -> Entity {
    let old = hit.event_target();
    *hit.event_target_mut() = next;
    old
}

#[derive(SystemParam)]
pub struct Frame<'w, 's> {
    #[system_param(validation_message = "Config is required")]
    pub settings: Res<'w, Config<bool>>,
    pub count: Local<'s, u32>,
}

#[derive(Message)]
pub enum Action {
    Select,
    Cancel,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, ScheduleLabel)]
pub struct Render;

#[derive(Clone, Debug, Eq, Hash, PartialEq, SystemSet)]
pub struct Draw;

pub fn inspect() {
    fn resource<T: Resource>() {}
    fn message<T: Message>() {}
    fn event<T: Event>() {}
    fn params<P: ReadOnlySystemParam>() {}
    fn mutability<T: Component<Mutability = Mutable>, U: Component<Mutability = Immutable>>() {}

    resource::<Config<bool>>();
    message::<Action>();
    event::<Click>();
    event::<Hit>();
    params::<Frame<'_, '_>>();
    mutability::<Pos, Selected>();
    let _: StorageType = Selected::STORAGE_TYPE;
    let _: ComponentCloneBehavior = Pos::clone_behavior();
    let _: Box<dyn ScheduleLabel> = Render.dyn_clone();
    let _: Box<dyn SystemSet> = Draw.dyn_clone();
}

#[derive(bevy_ecs::query::QueryData)]
#[query_data(mutable)]
pub struct Row {
    pub pos: &'static mut Pos,
}

pub fn read_row<'w>(row: RowReadOnlyItem<'w, '_>) -> &'w Pos {
    row.pos
}

pub fn update_row(mut row: RowItem<'_, '_>) {
    row.pos.0 += 1;
}
