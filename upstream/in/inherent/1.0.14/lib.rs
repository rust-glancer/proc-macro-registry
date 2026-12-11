mod model {
    use inherent::inherent;

    trait Counter {
        fn advance(&mut self, by: u64) -> u64;
    }

    pub struct Tally(pub u64);

    #[inherent]
    impl Counter for Tally {
        pub fn advance(&mut self, by: u64) -> u64 {
            self.0 += by;
            self.0
        }
    }

    trait Probe {
        fn ready(&self) -> bool {
            true
        }
    }

    #[inherent]
    impl<T> Probe for Carrier<T> {
        pub fn ready(&self) -> bool;
    }

    trait AsyncProbe {
        async fn answer(&self) -> i32;
    }

    #[inherent]
    impl<T> AsyncProbe for Carrier<T>
    where
        T: Sync,
    {
        pub async fn answer(&self) -> i32 {
            42
        }
    }

    pub struct Carrier<T>(pub T);
}

pub fn update() -> (u64, bool) {
    let mut tally = model::Tally(1);
    (tally.advance(2), model::Carrier(0).ready())
}

pub async fn answer() -> i32 {
    model::Carrier(0).answer().await
}
