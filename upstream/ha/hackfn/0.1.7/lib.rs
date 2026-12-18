use hackfn::hackfn;

pub struct Plus(pub u32);

#[hackfn]
impl Plus {
    pub fn call(&self, other: u32) -> u32 {
        self.0 + other
    }
}

pub fn apply(plus: Plus, value: u32) -> u32 {
    plus(value)
}
