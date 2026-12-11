#[faux::create]
pub struct Calculator {
    offset: u32,
}

#[faux::methods]
impl Calculator {
    pub fn total(&self, amount: u32) -> u32 {
        self.offset + amount
    }
}

pub fn example() -> Calculator {
    let mut calculator = Calculator::faux();
    faux::when!(calculator.total(_)).then_return(12);
    calculator
}

#[faux::create]
pub struct Measurement(pub usize, u32);

#[faux::create]
pub struct Handle;

pub fn extra_examples() -> (Measurement, Handle) {
    (Measurement::faux(), Handle::faux())
}
