#[test_fuzz::test_fuzz(rename = "small_value", no_auto_generate)]
pub fn is_one(value: u16) -> bool {
    value == 1
}
