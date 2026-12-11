use proptest::arbitrary::Arbitrary;
use proptest::strategy::{Map, Strategy};
use proptest_derive::Arbitrary as DeriveArbitrary;

#[derive(Debug, DeriveArbitrary)]
pub struct Unit;

pub fn unit_strategy() -> fn() -> Unit {
    Unit::arbitrary_with(())
}

#[derive(Debug, DeriveArbitrary)]
pub struct Wrapped {
    pub number: u8,
}

pub fn wrapped_strategy() -> Map<<u8 as Arbitrary>::Strategy, fn(u8) -> Wrapped> {
    Wrapped::arbitrary_with(Default::default())
}

#[derive(Debug, DeriveArbitrary)]
pub struct Bounded(#[proptest(strategy(make_number), filter = "checks::positive")] pub u8);

fn make_number() -> impl Strategy<Value = u8> {
    1..10
}

mod checks {
    pub fn positive(value: &u8) -> bool {
        *value > 0
    }
}

#[derive(Debug, DeriveArbitrary)]
pub struct Record {
    pub name: String,
    pub count: u32,
}

type RecordStrategy = Map<
    (
        <String as Arbitrary>::Strategy,
        <u32 as Arbitrary>::Strategy,
    ),
    fn((String, u32)) -> Record,
>;

pub fn record_strategy() -> RecordStrategy {
    Record::arbitrary_with(Default::default())
}
