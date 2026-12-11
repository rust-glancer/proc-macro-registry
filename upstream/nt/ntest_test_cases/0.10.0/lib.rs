#[cfg(test)]
mod tests {
    use ntest::test_case;

    mod inputs {
        pub const ONE: u8 = 1;
        pub const TWO: u8 = 2;
    }

    #[test_case(inputs::ONE, 2, name = "small")]
    #[test_case(inputs::TWO, 3, test_name = "larger")]
    fn check_successor(value: u8, expected: u8) {
        assert_eq!(value + 1, expected);
    }
}
