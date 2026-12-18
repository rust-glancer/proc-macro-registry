use educe::Educe;
use std::marker::PhantomData;

#[derive(Educe)]
#[educe(Debug, Default)]
pub struct Codec<Input, Output> {
    #[educe(Debug(ignore))]
    marker: PhantomData<(Input, Output)>,
}

pub struct Opaque;

pub fn codec() -> String {
    let codec = Codec::<Opaque, Opaque>::default();
    format!("{codec:?}")
}

fn initial() -> u16 {
    3
}

#[derive(Educe)]
#[educe(Debug, Default(new))]
pub struct Counter<T> {
    pub value: T,
    #[educe(Default(expression = initial()))]
    pub step: u16,
}

#[derive(Educe)]
#[educe(Debug(bound(false)), Default(bound(false)))]
pub struct Optional<T>(#[educe(Debug(ignore))] pub Option<T>);

pub fn counter() -> Counter<u32> {
    let _: Optional<Opaque> = Optional::default();
    Counter::new()
}
