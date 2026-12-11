#![cfg(test)]

use bevy_reflect::{FromReflect, Reflect, TypePath, TypeRegistry, reflect_trait};
use std::any::TypeId;

#[derive(TypePath)]
#[type_path = "engine::old"]
#[type_name = "Saved"]
struct StorageName;

#[reflect_trait]
pub trait ModelBytes {
    fn bytes(&self) -> usize;
}

#[derive(Reflect, FromReflect)]
#[reflect(from_reflect = false, ModelBytes)]
struct Model {
    data: u8,
    #[reflect(ignore, default = "empty_metadata")]
    metadata: u32,
}

fn empty_metadata() -> u32 {
    4
}

impl ModelBytes for Model {
    fn bytes(&self) -> usize {
        self.data.into()
    }
}

#[test]
fn type_path_uses_the_reflected_name() {
    assert_eq!(StorageName::type_path(), "engine::old::Saved");
    assert_eq!(StorageName::short_type_path(), "Saved");
    assert_eq!(StorageName::crate_name(), Some("engine"));
}

#[test]
fn reflection_can_reconstruct_and_downcast() {
    let original = Model {
        data: 7,
        metadata: 10,
    };
    let reflect_value: &dyn Reflect = &original;
    let reconstructed = Model::from_reflect(&original).unwrap();
    assert_eq!(reconstructed.metadata, 4);

    let mut registry = TypeRegistry::default();
    registry.register::<Model>();
    let adapter = registry
        .get_type_data::<ReflectModelBytes>(TypeId::of::<Model>())
        .unwrap();
    assert_eq!(adapter.get(reflect_value).unwrap().bytes(), 7);
}

pub struct RemoteModel {
    pub data: u8,
}

#[bevy_reflect::reflect_remote(RemoteModel)]
pub struct RemoteModelReflection {
    pub data: u8,
}

struct ExplicitPath;

bevy_reflect::impl_type_path!((in engine::old as Explicit) ExplicitPath);

#[test]
fn remote_wrapper_and_explicit_path_expose_their_traits() {
    use bevy_reflect::ReflectRemote;

    let remote = RemoteModel { data: 9 };
    let wrapped = RemoteModelReflection::into_wrapper(remote);
    assert_eq!(wrapped.as_remote().data, 9);
    assert_eq!(ExplicitPath::short_type_path(), "Explicit");
}

#[derive(Clone, Debug)]
struct LocalValue(u8);

bevy_reflect::impl_reflect_opaque!(LocalValue(Clone, Debug));

#[test]
fn opaque_values_can_be_reflected() {
    let value = LocalValue(7);
    let reconstructed = LocalValue::from_reflect(&value).unwrap();
    assert_eq!(reconstructed.0, 7);
    assert_eq!(LocalValue::short_type_path(), "LocalValue");
}
