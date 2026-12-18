#[derive(Clone, Debug, quickcheck_arbitrary_derive::QuickCheck)]
pub struct Job {
    pub id: u32,
    pub title: String,
}

#[derive(Clone, quickcheck_arbitrary_derive::QuickCheck)]
pub struct Pair(pub u8, pub bool);

#[derive(Clone, quickcheck_arbitrary_derive::QuickCheck)]
pub struct Empty;

#[derive(Clone, quickcheck_arbitrary_derive::QuickCheck)]
pub enum Mode {
    Text(String),
    Disabled,
}

pub fn arbitrary_job(generator: &mut quickcheck::Gen) -> Job {
    quickcheck::Arbitrary::arbitrary(generator)
}
