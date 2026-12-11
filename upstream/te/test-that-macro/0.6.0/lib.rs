#[cfg(test)]
mod tests {
    use test_that::TestResult;

    #[test_that::test]
    fn checks_unit() {
        assert_eq!(std::mem::size_of::<u8>(), 1);
    }

    #[test_that::test]
    fn checks_result() -> TestResult<()> {
        fallible()
    }

    fn fallible() -> TestResult<()> {
        Ok(())
    }
}
