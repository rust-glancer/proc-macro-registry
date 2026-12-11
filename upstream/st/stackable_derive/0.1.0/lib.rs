pub trait Stackable: Sized {
    type Output;

    fn stack(batch: Vec<Self>) -> Self::Output;
}

pub struct Sample(pub Vec<u8>);

impl Stackable for Sample {
    type Output = Self;

    fn stack(batch: Vec<Self>) -> Self {
        Self(batch.into_iter().flat_map(|value| value.0).collect())
    }
}

#[derive(stackable_derive::Stackable)]
pub struct Batch {
    pub left: Sample,
    pub right: Sample,
}
