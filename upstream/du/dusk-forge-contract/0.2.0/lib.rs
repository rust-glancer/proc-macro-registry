#[dusk_forge_contract::contract]
pub mod ledger {
    pub struct Ledger {
        count: u32,
    }

    impl Ledger {
        pub const fn new() -> Self {
            Self { count: 0 }
        }

        pub fn count(&self) -> u32 {
            self.count
        }
    }
}
