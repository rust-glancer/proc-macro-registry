#[cfg(test)]
mod tests {
    use renamed::test_runner::Config;

    fn runner() -> Config {
        Config::with_cases(16)
    }

    #[renamed::property_test(config = runner(), proptest_path = ::renamed)]
    fn bounded(_prefix: u8, #[strategy = 0u8..10] value: u8) {
        assert!(value < 10);
    }
}
