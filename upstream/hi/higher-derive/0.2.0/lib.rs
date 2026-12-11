use higher::{Bifunctor, Functor};

#[derive(higher_derive::Functor)]
pub struct Wrapped<T>(pub T);

#[derive(higher_derive::Bifunctor)]
pub struct Both<A, B>(pub A, pub B);

pub fn count(value: Wrapped<String>) -> Wrapped<usize> {
    value.fmap(|text| text.len())
}

pub fn map_pair(pair: Both<String, bool>) -> Both<usize, bool> {
    pair.bimap(|value| value.len(), |value| !value)
}
