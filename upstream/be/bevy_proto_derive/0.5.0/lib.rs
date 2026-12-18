use bevy::prelude::{Component, Entity, FromReflect, Handle, Reflect, Resource};
use bevy_proto::prelude::{Prototype, Schematic};
use bevy_proto_derive::impl_external_schematic;

// The backend uses its own hidden macro internally, under these module names.
pub use bevy_proto::backend::{deps, proto, schematics, tree};

#[derive(Component, Reflect, FromReflect, Schematic)]
pub struct Health(pub u32);

#[derive(Resource, Reflect, FromReflect, Schematic)]
#[schematic(kind = "resource")]
pub enum Difficulty {
    Normal,
    Hard,
}

#[derive(Component, Reflect, Schematic)]
#[schematic(input(vis = pub, name = TargetData))]
pub struct Target {
    #[schematic(entity)]
    pub owner: Entity,
    #[schematic(from = u16)]
    pub score: u32,
    #[schematic(asset(lazy))]
    pub child: Handle<Prototype>,
    #[schematic(asset(path = "example.prototype.ron"))]
    pub prefab: Handle<Prototype>,
    pub visible: bool,
}

pub fn inspect(input: TargetData) -> (tree::EntityAccess, u16, proto::ProtoAsset, bool) {
    (input.owner, input.score, input.child, input.visible)
}

#[derive(Component, Reflect)]
pub struct Strength(pub u32);

impl_external_schematic! {
    #[schematic(from = StrengthData)]
    struct Strength {}

    #[derive(Reflect, FromReflect)]
    pub struct StrengthData(pub u16);

    impl From<StrengthData> for Strength {
        fn from(value: StrengthData) -> Self {
            Self(value.0.into())
        }
    }
}

#[derive(Component, Reflect, FromReflect)]
pub struct Position(pub f32);

impl_external_schematic! {
    struct Position {}
}

pub fn check_inputs() {
    fn check<T: Schematic<Input = I>, I>() {}
    check::<Health, Health>();
    check::<Difficulty, Difficulty>();
    check::<Target, TargetData>();
    check::<Strength, StrengthData>();
    check::<Position, Position>();
}
