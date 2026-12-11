use dupe::{Clone_, Copy_, Dupe, Dupe_};

#[derive(Clone, Dupe)]
pub struct Holder<T>(T);

#[derive(Clone_, Dupe_)]
pub struct Shared<T> {
    value: std::sync::Arc<T>,
}

#[derive(Clone_, Copy_)]
pub struct Ref<'a, T>(&'a T);

pub fn borrow_again<'a, T>(value: Ref<'a, T>) -> Ref<'a, T> {
    value
}

pub fn duplicate<T>(value: &Shared<T>) -> Shared<T> {
    value.dupe()
}

#[derive(Clone, Dupe)]
pub struct Bounded<T: Copy>(T);

pub fn bounded_again<T: Copy + Dupe>(value: &Bounded<T>) -> Bounded<T> {
    value.dupe()
}
