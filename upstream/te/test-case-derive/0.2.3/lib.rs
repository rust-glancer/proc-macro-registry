use test_case_derive::test_case;

#[test_case(Some(2), None => 2 :: "adding zero")]
fn addition(left: Option<u8>, right: Option<u8>) -> u8 {
    left.unwrap_or(0) + right.unwrap_or(0)
}

#[test_case(-1, -2 => -3 :: "negative numbers")]
fn add(left: i32, right: i32) -> i32 {
    left + right
}
