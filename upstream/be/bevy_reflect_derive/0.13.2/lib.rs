use bevy_reflect::{FromReflect, Reflect, TypePath};

#[derive(Reflect)]
pub struct Snapshot<T> {
    pub data: T,
    #[reflect(ignore, default = "empty_revision")]
    pub revision: u32,
}

fn empty_revision() -> u32 {
    0
}

pub fn restore(value: &dyn bevy_reflect::Reflect) -> Option<Snapshot<u32>> {
    Snapshot::<u32>::from_reflect(value)
}

#[derive(Reflect, FromReflect)]
#[reflect(from_reflect = false,)]
pub enum Change {
    Updated(u32),
    Removed,
}

#[derive(TypePath)]
#[type_path = "archive"]
#[type_name = "Entry"]
pub struct Record;

pub struct Position {
    pub row: i32,
}

bevy_reflect::impl_reflect!(
    #[type_path = "archive"]
    struct Position {
        row: i32,
    }
);

#[derive(Clone)]
pub struct Key(pub u32);

bevy_reflect::impl_reflect_value!((in archive) Key);

pub struct Slot<T>(pub T);

bevy_reflect::impl_type_path!((in archive) Slot<T>);

pub fn slot_path() -> &'static str {
    Slot::<u32>::type_path()
}

#[test]
fn round_trip() {
    let snapshot = Snapshot {
        data: 7u32,
        revision: 5,
    };
    assert_eq!(restore(&snapshot).unwrap().revision, 0);
    assert_eq!(Record::type_path(), "archive::Entry");
    assert_eq!(slot_path(), "archive::Slot<u32>");
    let position = Position { row: 5 };
    assert_eq!(Position::from_reflect(&position).unwrap().row, 5);
    assert_eq!(Key::from_reflect(&Key(3)).unwrap().0, 3);
}
