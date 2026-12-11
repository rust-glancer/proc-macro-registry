use eiffel_macros_gen::contract;

pub struct Counter(u32);

impl Counter {
    fn valid(&self) -> bool {
        self.0 < 100
    }

    #[contract(valid)]
    fn advance(&mut self, amount: u32) -> u32 {
        self.0 += amount;
        self.0
    }
}

pub fn advance(counter: &mut Counter, amount: u32) -> u32 {
    counter.advance(amount)
}
