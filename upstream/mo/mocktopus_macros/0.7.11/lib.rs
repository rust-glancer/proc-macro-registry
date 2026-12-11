use mocktopus::macros::{mockable, not_mockable};
use mocktopus::mocking::{MockResult, Mockable};

#[mockable]
pub fn number() -> u32 {
    7
}

#[not_mockable]
pub fn always_original() -> u32 {
    10
}

pub fn replace_number() -> u32 {
    number.mock_safe(|| MockResult::Return(42));
    let value = number();
    number.clear_mock();
    value
}
