#[cfg(test)]
mod fixtures {
    use rstest::rstest;
    use rstest_reuse::{apply, template};

    #[template]
    #[export]
    #[hidden]
    #[rstest]
    #[case(0)]
    #[case(1)]
    fn small_values(#[case] input: u8) {}

    #[apply(small_values)]
    fn checks(input: u8) {
        assert!(input < 2);
    }
}
