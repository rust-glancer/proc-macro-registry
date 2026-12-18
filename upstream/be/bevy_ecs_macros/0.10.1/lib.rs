use bevy_ecs::{
    bundle::Bundle,
    component::{Component, SparseStorage, TableStorage},
    query::WorldQuery,
    schedule::{BaseSystemSet, FreeSystemSet, ScheduleLabel, States, SystemSet},
    system::{Local, ParamSet, Res, ResMut, Resource, SystemParam},
};

#[derive(Component)]
pub struct Position(pub i32);

#[derive(Component)]
#[component(storage = "SparseSet")]
pub struct Hidden;

#[derive(Resource)]
pub struct Settings {
    pub limit: u32,
}

#[derive(Bundle)]
pub struct Sprite {
    pub position: Position,
    pub hidden: Hidden,
    #[bundle(ignore)]
    pub tag: String,
}

#[derive(SystemParam)]
pub struct Frame<'w, 's> {
    pub settings: Res<'w, Settings>,
    pub count: Local<'s, u32>,
    #[system_param(ignore)]
    pub temporary: bool,
}

#[derive(SystemSet, Clone, Debug, Eq, Hash, PartialEq)]
#[system_set(base)]
pub struct Update;

#[derive(SystemSet, Clone, Debug, Eq, Hash, PartialEq)]
pub struct Physics;

#[derive(ScheduleLabel, Clone, Debug, Eq, Hash, PartialEq)]
pub struct Tick;

#[derive(States, Clone, Debug, Default, Eq, Hash, PartialEq)]
pub enum Mode {
    #[default]
    Menu,
    Game,
}

#[derive(WorldQuery)]
#[world_query(mutable)]
pub struct MoveSprite {
    pub position: &'static mut Position,
    #[world_query(ignore)]
    pub distance: u32,
}

pub fn simulate(mut row: MoveSpriteItem<'_>) -> u32 {
    row.position.0 += 1;
    row.distance
}

pub fn inspect(row: MoveSpriteReadOnlyItem<'_>) -> i32 {
    row.position.0
}

pub fn check_traits() {
    fn require<T: Component<Storage = TableStorage>, U: Component<Storage = SparseStorage>>() {}
    fn bundle<B: Bundle>() {}
    fn params<P: SystemParam>() {}
    fn sets<A: BaseSystemSet, B: FreeSystemSet>() {}

    require::<Position, Hidden>();
    bundle::<Sprite>();
    params::<Frame<'_, '_>>();
    sets::<Update, Physics>();
    let _: Box<dyn ScheduleLabel> = Tick.dyn_clone();
    assert!(Update.is_base());
    let _: std::array::IntoIter<Mode, 2> = Mode::variants();
}

pub fn advance(mut params: ParamSet<(Res<Settings>, ResMut<Settings>)>) {
    let next = params.p0().limit + 1;
    params.p1().limit = next;
}

pub const DENSE: bool = MoveSprite::IS_DENSE;
