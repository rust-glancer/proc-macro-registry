#![cfg(test)]

#[allure_cargotest::allure_test(name = "Checks", id = "17")]
#[test]
fn checks() {
    verify(known_value());
}

#[allure_cargotest::step(name = "Known value")]
fn known_value() -> u8 {
    2
}

#[allure_cargotest::log_asserts]
fn verify(value: u8) {
    assert_eq!(value, 2);
}
