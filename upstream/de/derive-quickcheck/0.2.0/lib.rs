use derive_quickcheck::QuickCheck;
use quickcheck::{Arbitrary, Gen};

#[derive(Clone, Debug, QuickCheck)]
pub struct Sample {
    pub count: u32,
    pub label: String,
}

#[derive(Clone, Debug, QuickCheck)]
pub struct Coordinate(pub i32, pub i32);

pub fn sample(generator: &mut Gen) -> Sample {
    Sample::arbitrary(generator)
}

#[derive(Clone, Debug, QuickCheck)]
pub enum Choice {
    First,
    Final,
}

pub fn choose(generator: &mut Gen) -> Choice {
    Choice::arbitrary(generator)
}
