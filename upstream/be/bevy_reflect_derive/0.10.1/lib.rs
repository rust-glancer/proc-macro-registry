use bevy_reflect::{reflect_trait, FromReflect, FromType, Reflect, TypeUuid, Uuid};

#[reflect_trait]
pub trait Revision {
    fn revision(&self) -> u32;
}

#[derive(Reflect, FromReflect, TypeUuid)]
#[uuid = "d4c36d55-f159-4a15-bc5d-2e405c7e965c"]
#[reflect(Revision)]
pub struct Snapshot {
    pub label: String,
    #[reflect(ignore, default = "empty_revision")]
    pub revision: u32,
}

fn empty_revision() -> u32 {
    0
}

impl Revision for Snapshot {
    fn revision(&self) -> u32 {
        self.revision
    }
}

pub fn revision(snapshot: &Snapshot) -> Option<u32> {
    let adapter = <ReflectRevision as FromType<Snapshot>>::from_type();
    adapter.get(snapshot).map(|value| value.revision())
}

pub const IDENTIFIER: Uuid = Snapshot::TYPE_UUID;

#[derive(Clone)]
pub struct Key(pub u32);

bevy_reflect::impl_reflect_value!(Key);
bevy_reflect::impl_from_reflect_value!(Key);
bevy_reflect::impl_type_uuid!(Key, "64d36acb-adb9-48f4-89a0-62f662da7df5");

pub struct Position {
    pub row: i32,
}

bevy_reflect::impl_reflect_struct!(
    struct Position {
        row: i32,
    }
);

#[derive(Reflect, FromReflect)]
pub enum Event {
    Changed(Position),
    Reset,
}

#[test]
fn round_trip() {
    let source = Snapshot {
        label: "latest".into(),
        revision: 2,
    };
    assert_eq!(revision(&source), Some(2));
    assert_eq!(Snapshot::from_reflect(&source).unwrap().revision, 0);
    assert_ne!(IDENTIFIER, Key::TYPE_UUID);
    assert_eq!(Key::from_reflect(&Key(3)).unwrap().0, 3);
    let position = Position { row: 8 };
    assert_eq!(Position::from_reflect(&position).unwrap().row, 8);
}
