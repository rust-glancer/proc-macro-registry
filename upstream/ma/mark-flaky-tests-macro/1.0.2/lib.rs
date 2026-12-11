#[cfg(test)]
mod tests {
    use mark_flaky_tests::flaky;

    #[flaky]
    fn check() {
        assert_eq!(String::from("ready").len(), 5);
    }

    #[flaky]
    #[test]
    fn result() -> Result<(), std::num::ParseIntError> {
        assert_eq!("7".parse::<u8>()?, 7);
        Ok(())
    }
}
