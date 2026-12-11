#[p_test::p_test(small, (1, 2), larger, (3, 6))]
fn doubles(value: u8, expected: u8) {
    assert_eq!(value * 2, expected);
}
