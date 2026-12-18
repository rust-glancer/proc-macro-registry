#![cfg(test)]

use bevy_derive::{Deref, DerefMut, EnumVariantMeta};

#[derive(Deref)]
struct Single<T: Clone = String>(T);

#[derive(Deref, DerefMut)]
struct Wrapped<T> {
    other: u32,
    #[deref]
    inner: T,
}

#[derive(EnumVariantMeta)]
enum Mode<T>
where
    T: Clone,
{
    Simple,
    With(T),
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, bevy_app::AppLabel)]
struct Label<T: Clone>(T);

#[test]
fn derives_add_targets_metadata_and_a_label() {
    let single = Single(String::from("first"));
    assert_eq!(single.as_str(), "first");

    let mut wrapped = Wrapped {
        other: 7,
        inner: String::from("second"),
    };
    wrapped.push('!');
    assert_eq!(wrapped.as_str(), "second!");
    assert_eq!(wrapped.other, 7);

    let with = Mode::With(1_u32);
    assert_eq!(with.enum_variant_index(), 1);
    assert_eq!(with.enum_variant_name(), "With");
    assert_eq!(Mode::<u32>::Simple.enum_variant_name(), "Simple");

    let label: &dyn bevy_app::AppLabel = &Label(1_u32);
    let _: Box<dyn bevy_app::AppLabel> = label.dyn_clone();
}

#[cfg(not(target_os = "android"))]
mod mobile_entrypoint {
    #[bevy_derive::bevy_main]
    pub fn main() {}
}

#[cfg(not(target_os = "android"))]
#[test]
fn main_keeps_its_signature() {
    let _: fn() = mobile_entrypoint::main;
}

#[cfg(feature = "check-negative")]
fn single_is_read_only() {
    fn requires_deref_mut<T: std::ops::DerefMut>() {}
    requires_deref_mut::<Single>(); // expected-error E0277
}
