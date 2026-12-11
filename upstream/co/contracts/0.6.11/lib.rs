#[contracts::requires(value < u32::MAX)]
#[contracts::ensures(ret > value)]
pub fn increment(value: u32) -> u32 {
    value + 1
}

#[contracts::contract(
    debug_requires(amount > 0),
    test_ensures(ret >= amount),
)]
pub fn apply(amount: usize) -> usize {
    amount
}

pub struct Bounded {
    count: u32,
    capacity: u32,
}

impl Bounded {
    #[contracts::invariant(self.count <= self.capacity)]
    pub fn remaining(&self) -> u32 {
        self.capacity - self.count
    }
}
