#![cfg(test)]

use bevy_ecs::{
    component::{Component, ComponentCloneBehavior, Immutable, Mutable, StorageType},
    entity::Entity,
    lifecycle::{ComponentHook, HookContext},
    prelude::{Component as EcsComponent, Resource as EcsResource},
    resource::Resource,
    world::{DeferredWorld, World},
};

#[derive(EcsResource)]
struct Settings(u32);

#[derive(EcsComponent, Default)]
struct Tag;

#[derive(EcsComponent)]
struct Config(u8);

fn make_config() -> Config {
    Config(7)
}

fn initialize(_: DeferredWorld<'_>, _: HookContext) {}

#[derive(EcsResource)]
#[component(immutable, on_add = initialize)]
#[require(Tag, Config = make_config())]
struct Cache<T: Clone = String, const N: usize = 2>([T; N])
where
    T: Default + std::fmt::Debug;

#[derive(EcsComponent)]
enum Direction {
    Left,
}

#[derive(EcsComponent)]
struct Borrowed<'a: 'static, 'b: 'static>(&'a u8, &'b u8);

#[derive(EcsComponent)]
#[component(
    storage = "SparseSet",
    immutable,
    on_insert,
    on_despawn = build_hook("removed"),
    clone_behavior = Ignore,
)]
struct Target(#[entities] Entity);

impl Target {
    fn on_insert(_: DeferredWorld<'_>, _: HookContext) {}
}

fn build_hook(_: &str) -> ComponentHook {
    initialize
}

const _: () = {
    assert!(matches!(Settings::STORAGE_TYPE, StorageType::SparseSet));
    assert!(matches!(
        Cache::<String, 2>::STORAGE_TYPE,
        StorageType::SparseSet
    ));
    assert!(matches!(Direction::STORAGE_TYPE, StorageType::Table));
    assert!(matches!(Target::STORAGE_TYPE, StorageType::SparseSet));
};

#[test]
fn resources_are_components_with_the_selected_mutability() {
    fn immutable_resource<R: Resource<Mutability = Immutable>>() {}
    fn mutable_resource<R: Resource<Mutability = Mutable>>() {}

    mutable_resource::<Settings>();
    immutable_resource::<Cache<u32, 1>>();

    let mut world = World::new();
    world.insert_resource(Settings(1));
    world.resource_mut::<Settings>().0 = 2;
    assert_eq!(world.resource::<Settings>().0, 2);

    world.insert_resource(Cache([42_u32]));
    assert_eq!(world.resource::<Cache<u32, 1>>().0, [42]);
    assert!(<Cache<u32, 1> as Component>::on_add().is_some());
    let mut query = world.query::<(&Cache<u32, 1>, &Tag, &Config)>();
    let (_, _, config) = query.single(&world).unwrap();
    assert_eq!(config.0, 7);
}

#[test]
fn component_options_set_mutability_and_hooks() {
    fn immutable_component<C: Component<Mutability = Immutable>>() {}
    fn mutable_component<C: Component<Mutability = Mutable>>() {}

    mutable_component::<Direction>();
    mutable_component::<Borrowed<'static, 'static>>();
    immutable_component::<Target>();
    assert!(<Target as Component>::on_insert().is_some());
    assert!(<Target as Component>::on_despawn().is_some());
    assert!(matches!(
        Target::clone_behavior(),
        ComponentCloneBehavior::Ignore
    ));

    let mut world = World::new();
    let other = world.spawn(Direction::Left).id();
    let borrowed = world.spawn(Borrowed(&1, &2)).id();
    let Borrowed(first, second) = world.get::<Borrowed<'static, 'static>>(borrowed).unwrap();
    assert_eq!((**first, **second), (1, 2));
    let target = world
        .spawn(Target(other))
        .get::<Target>()
        .expect("target was inserted")
        .0;
    assert_eq!(target, other);
}

#[cfg(feature = "check-negative")]
fn immutable_resources_cannot_be_borrowed_mutably(world: &mut World) {
    world.resource_mut::<Cache<u32, 1>>(); // expected-error E0271
}

#[derive(bevy_ecs::bundle::Bundle)]
struct Parts(Tag, #[bundle(ignore)] u8);

#[derive(bevy_ecs::bundle::Bundle)]
#[bundle(ignore_from_components)]
struct InsertOnly {
    config: Config,
}

#[derive(bevy_ecs::message::Message)]
struct Finished<T = usize>(T)
where
    T: Clone;

#[derive(bevy_ecs::event::Event)]
struct Global;

type CustomTrigger = bevy_ecs::event::GlobalTrigger;

#[derive(bevy_ecs::event::Event)]
#[event(trigger = CustomTrigger)]
struct Custom;

#[derive(bevy_ecs::entity::MapEntities)]
struct Connection(#[entities] Entity);

#[derive(bevy_ecs::world::FromWorld)]
enum Mode {
    #[from_world]
    Loaded(Tag),
    Empty,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, bevy_ecs::schedule::ScheduleLabel)]
struct TestSchedule;

#[derive(Clone, Debug, Hash, PartialEq, Eq, bevy_ecs::schedule::SystemSet)]
struct Group<T: Clone>(T)
where
    T: Copy;

#[derive(bevy_ecs::system::SystemParam)]
struct Params<'w, 's> {
    #[system_param(validation_message = "settings are needed")]
    settings: bevy_ecs::system::Res<'w, Settings>,
    attempts: bevy_ecs::system::Local<'s, usize>,
}

#[test]
fn derived_types_implement_their_public_traits() {
    fn require_bundle<B: bevy_ecs::bundle::Bundle<Effect = ()>>() {}
    fn require_reconstructible<B: bevy_ecs::bundle::BundleFromComponents>() {}
    fn require_message<M: bevy_ecs::message::Message>() {}
    fn require_event<E: for<'a> bevy_ecs::event::Event<Trigger<'a> = CustomTrigger>>() {}
    fn require_map_entities<M: bevy_ecs::entity::MapEntities>() {}
    fn require_schedule<L: bevy_ecs::schedule::ScheduleLabel>() {}
    fn require_system_set<S: bevy_ecs::schedule::SystemSet>() {}
    fn require_read_only<P: bevy_ecs::system::ReadOnlySystemParam>() {}

    require_bundle::<Parts>();
    require_bundle::<InsertOnly>();
    require_reconstructible::<Parts>();
    require_message::<Finished<u32>>();
    require_event::<Global>();
    require_event::<Custom>();
    require_map_entities::<Connection>();
    require_schedule::<TestSchedule>();
    require_system_set::<Group<u32>>();
    require_read_only::<Params<'_, '_>>();
    let mode = <Mode as bevy_ecs::world::FromWorld>::from_world(&mut World::new());
    assert!(matches!(mode, Mode::Loaded(_)));
}

#[allow(dead_code)]
fn rebind_params<'w, 's>(
    param: <Params<'static, 'static> as bevy_ecs::system::SystemParam>::Item<'w, 's>,
) -> Params<'w, 's> {
    param
}

#[cfg(feature = "check-negative")]
fn cannot_reconstruct_insert_only() {
    fn require_reconstructible<B: bevy_ecs::bundle::BundleFromComponents>() {}
    require_reconstructible::<InsertOnly>(); // expected-error E0277
}

#[derive(bevy_ecs::event::EntityEvent)]
#[entity_event(propagate = &'static bevy_ecs::hierarchy::ChildOf, auto_propagate)]
struct Damage {
    #[event_target]
    victim: Entity,
}

#[derive(bevy_ecs::event::EntityEvent)]
struct Ping(Entity);

#[test]
fn entity_events_use_the_written_target() {
    use bevy_ecs::event::{EntityEvent, SetEntityEventTarget};

    let mut world = World::new();
    let first = world.spawn_empty().id();
    let second = world.spawn_empty().id();
    let mut event = Damage { victim: first };
    assert_eq!(event.event_target(), first);
    event.set_event_target(second);
    assert_eq!(event.event_target(), second);
    assert_eq!(Ping(first).event_target(), first);
}

#[derive(bevy_ecs::query::QueryData)]
#[query_data(mutable, contiguous(all))]
struct ConfigQuery {
    setting: &'static mut Config,
}

#[derive(bevy_ecs::query::QueryFilter)]
struct Tagged(bevy_ecs::query::With<Tag>);

#[test]
fn filtered_queries_have_shared_and_mutable_items() {
    use bevy_ecs::query::{QueryData, QueryFilter};

    fn read_only<D: QueryData<ReadOnly = ConfigQueryReadOnly>>() {}
    read_only::<ConfigQuery>();
    assert!(Tagged::IS_ARCHETYPAL);

    let mut world = World::new();
    world.spawn((Config(1), Tag));
    world.spawn(Config(2));
    let mut query = world.query_filtered::<ConfigQuery, Tagged>();
    let mut item: ConfigQueryItem<'_, '_> = query.single_mut(&mut world).unwrap();
    item.setting.0 = 7;
    let shared: ConfigQueryReadOnlyItem<'_, '_> = query.single(&world).unwrap();
    assert_eq!(shared.setting.0, 7);
}

#[allow(dead_code)]
fn contiguous_items(
    _: ConfigQueryContiguousItem<'_, '_>,
    _: ConfigQueryReadOnlyContiguousItem<'_, '_>,
) {
}

use bevy_ecs::template::{EntityTemplate, Template};

#[derive(bevy_ecs::template::FromTemplate)]
struct Link {
    #[template(built_in)]
    parent: Option<Entity>,
    #[template(EntityTemplate)]
    child: Entity,
    order: u32,
}

#[test]
fn templates_use_the_selected_field_types() {
    use bevy_ecs::template::{FromTemplate, OptionTemplate};

    let link: LinkTemplate = <Link as FromTemplate>::Template::default();
    let _: &OptionTemplate<EntityTemplate> = &link.parent;
    let _: &EntityTemplate = &link.child;
    assert_eq!(link.clone_template().order, 0);
}
