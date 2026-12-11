use koruma::{validator, Koruma, Validate};

#[validator]
#[derive(Clone, Debug)]
pub struct Range {
    min: i32,
    max: i32,
    #[koruma(value)]
    stored: i32,
}

impl Validate<i32> for Range {
    fn validate(&self, input: &i32) -> bool {
        *input >= self.min && *input <= self.max
    }
}

#[derive(Koruma)]
#[koruma(try_new)]
pub struct Account {
    #[koruma(Range.min(1).max(20))]
    number: i32,
    name: String,
}

pub fn account(number: i32, name: String) -> Result<Account, AccountKorumaValidationError> {
    Account::try_new(number, name)
}
