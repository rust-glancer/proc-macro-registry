use proptest::{arbitrary::Arbitrary, strategy::BoxedStrategy};

#[derive(Debug, Default)]
pub struct Settings {
    pub minimum: u8,
}

#[derive(Debug, test_strategy::Arbitrary)]
#[arbitrary(args = Settings)]
pub struct Item {
    #[strategy(args.minimum..10)]
    #[filter(|value| *value < 10)]
    pub value: u8,
}

pub fn generator() -> BoxedStrategy<Item> {
    Item::arbitrary_with(Settings { minimum: 3 })
}

#[cfg(test)]
mod tests {
    const COUNT: u32 = 4;

    #[test_strategy::proptest(cases = COUNT)]
    fn checks(#[strategy(3u8..10)] value: u8) {
        assert!(value >= 3);
    }
}
