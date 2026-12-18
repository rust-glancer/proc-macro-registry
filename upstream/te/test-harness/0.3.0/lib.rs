#[cfg(test)]
mod tests {
    fn harness(test: impl FnOnce(String)) {
        test("test".into());
    }

    #[test_harness::test(harness)]
    fn elided(value: String) {
        assert_eq!(value, "test");
    }

    #[test_harness::test(harness = self::harness)]
    fn explicit(value: String) {
        assert_eq!(value, "test");
    }
}

#[cfg(test)]
mod built_in_tests {
    fn harness(test: impl FnOnce(String)) {
        test("test".into());
    }

    #[test_harness::test(harness)]
    #[should_panic]
    fn fails(value: String) {
        panic!("{value}");
    }

    #[test_harness::test]
    fn no_harness() {}
}
