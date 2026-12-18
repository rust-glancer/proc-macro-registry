use bevy_reflect::{FromReflect, Reflect};

#[derive(Clone, Debug, PartialEq)]
pub struct Key(pub u32);

bevy_reflect::impl_reflect_value!(Key(Debug, PartialEq));
bevy_reflect::impl_from_reflect_value!(Key);

pub fn recover(key: &Key) -> Option<Key> {
    let value = key.clone_value();
    Key::from_reflect(&*value)
}

#[test]
fn round_trip() {
    assert_eq!(recover(&Key(5)), Some(Key(5)));
}
