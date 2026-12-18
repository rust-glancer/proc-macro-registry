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
#[reflect(from_reflect = false, ModelBytes,)]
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

bevy_reflect::impl_reflect_opaque!((in engine::old) LocalValue(Clone, Debug));

#[test]
fn opaque_values_can_be_reflected() {
    let value = LocalValue(7);
    let reconstructed = LocalValue::from_reflect(&value).unwrap();
    assert_eq!(reconstructed.0, 7);
    assert_eq!(LocalValue::short_type_path(), "LocalValue");
}

struct Cell {
    row: u16,
}

bevy_reflect::impl_reflect!(
    #[type_path = "engine::grid"]
    struct Cell {
        row: u16,
    }
);

#[derive(Reflect, Clone)]
#[reflect(opaque, from_reflect = false)]
struct ManualValue(u8);

bevy_reflect::impl_from_reflect_opaque!(ManualValue);

#[derive(TypePath)]
struct Array<T: Clone, const N: usize = 4>([T; N])
where
    T: Send;

#[test]
fn existing_types_and_standalone_reconstruction() {
    let cell = Cell { row: 4 };
    assert_eq!(bevy_reflect::structs::Struct::field_len(&cell), 1);
    assert_eq!(Cell::from_reflect(&cell).unwrap().row, 4);
    let cloned = ManualValue::from_reflect(&ManualValue(9)).unwrap();
    assert_eq!(cloned.0, 9);
    assert_eq!(Array::<u16>::type_ident(), Some("Array"));
}

#[derive(Reflect, FromReflect)]
#[reflect(from_reflect = false,)]
struct Sample<T>(T);

struct Slot<T>(T);

bevy_reflect::impl_type_path!((in engine::grid) Slot<T>);

#[derive(Clone)]
struct Stored<T>(T);

bevy_reflect::impl_reflect_opaque!((in engine::grid) Stored<T: Clone + Send + Sync>(Clone));

#[test]
fn generic_values_keep_their_type_arguments() {
    let Sample(value) = Sample::<u32>::from_reflect(&Sample(8u32)).unwrap();
    assert_eq!(value, 8);
    assert_eq!(Slot::<u32>::type_path(), "engine::grid::Slot<u32>");
    let Stored(value) = Stored::<u32>::from_reflect(&Stored(5u32)).unwrap();
    assert_eq!(value, 5);
}

#[derive(Reflect)]
#[reflect(where T: Default)]
#[reflect(where U: Clone)]
pub struct Pair<T, U>(T, U);

// Only the last where clause applies. The first field does not implement Default.
#[derive(Reflect)]
struct NoDefault;

fn require_reflect<T: Reflect>() {}
const _: fn() = require_reflect::<Pair<NoDefault, u32>>;
