use core::marker::PhantomData;
use derive_where::derive_where as impl_with;

#[impl_with(Clone, Debug)]
pub struct Wrapper<T>(PhantomData<T>);

#[impl_with(Clone, Debug; T)]
pub struct Bounded<T, U>(T, PhantomData<U>);

pub trait Extra: Clone + core::fmt::Debug {}

#[impl_with(Clone, Debug; T: Extra)]
pub struct Explicit<T>(PhantomData<T>);

#[impl_with(Eq, PartialEq, Hash)]
pub struct Skipped<T>(#[derive_where(skip)] T);

#[impl_with(Default)]
pub enum State<T> {
    #[derive_where(default)]
    Empty(PhantomData<T>),
    Other,
}

#[test]
fn callers_can_use_the_requested_traits() {
    struct NoTraits;

    fn clone_and_format<T: Clone + core::fmt::Debug>() {}

    clone_and_format::<Wrapper<NoTraits>>();
    clone_and_format::<Bounded<u32, NoTraits>>();
    fn comparable<T: Eq + core::hash::Hash>() {}

    comparable::<Skipped<NoTraits>>();
    let _: State<NoTraits> = State::default();
}

#[impl_with(Clone, PartialEq; T, U)]
pub struct Pair<T, U, Tag>(T, U, PhantomData<Tag>);

#[impl_with(Clone;)]
pub struct Marker<T>(PhantomData<T>);

const _: fn() = || {
    fn check<T: Clone + PartialEq>() {}
    struct NoTraits;
    check::<Pair<u8, String, NoTraits>>();
};

#[impl_with(Clone, Debug; T, U: Extra + Send, V)]
pub struct Mixed<T, U, V>(T, U, V);

impl Extra for u16 {}

pub fn mixed(value: &Mixed<u8, u16, String>) -> Mixed<u8, u16, String> {
    value.clone()
}
