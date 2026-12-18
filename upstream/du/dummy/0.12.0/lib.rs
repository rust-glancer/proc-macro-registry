#![cfg(test)]

extern crate fake as fake_alias;

use fake::{Dummy, Fake, Faker};

mod ids {
    pub type RawId = u32;
    pub const GENERATOR: std::ops::RangeInclusive<RawId> = 4..=4;
}

#[derive(Dummy)]
struct Record {
    #[dummy(faker = "ids::GENERATOR", from = "ids::RawId")]
    id: u64,
    #[dummy(default)]
    optional: bool,
}

#[derive(Dummy)]
struct Wrapped<T = u32>(T)
where
    T: Clone;

#[derive(Dummy)]
struct Pair<A, B>(A, B);

#[derive(Dummy)]
struct Row<'a, A: Copy, B, const N: usize = 2>(A, B, #[dummy(default)] Option<&'a [u8; N]>)
where
    B: Clone;

#[derive(fake_alias::Dummy)]
#[dummy(crate_name = "::fake_alias")]
struct Renamed(bool);

#[test]
fn dummy_is_available_through_the_public_facade() {
    fn wrapped<T: Dummy<Faker> + Clone>() -> Wrapped<T> {
        Faker.fake()
    }

    let generated: Record = Faker.fake();
    assert_eq!(generated.id, 4);
    assert!(!generated.optional);
    let _: Wrapped<u32> = wrapped();
    let _: Pair<u32, bool> = Faker.fake();
    let Row(_, _, data): Row<'_, u32, bool> = Faker.fake();
    assert!(data.is_none());
    let _: Renamed = Faker.fake();
}
