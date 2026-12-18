#[cfg(test)]
mod examples {
    use test_case::{case, test_matrix};

    const INPUT: u8 = 2;
    const EXPECTED: u8 = 4;
    const MIN_SUM: u8 = 10;

    #[case(INPUT => EXPECTED; "small input")]
    #[case(3 => using assert_positive)]
    #[case(3 => is greater_than EXPECTED)]
    fn double(value: u8) -> u8 {
        value * 2
    }

    fn assert_positive(value: u8) {
        assert!(value > 0);
    }

    #[case(INPUT => matches Some(value) if value == INPUT)]
    fn nonzero(value: u8) -> Option<u8> {
        (value > 0).then_some(value)
    }

    #[test_matrix([2, 3], 11..=12 => with |sum| assert!(sum > MIN_SUM))]
    fn sum(left: u8, right: u8) -> u8 {
        left + right
    }
}
