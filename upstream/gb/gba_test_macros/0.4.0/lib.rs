#![cfg_attr(test, feature(custom_test_frameworks))]

#[cfg(test)]
mod tests {
    #[gba_test::test]
    #[ignore = "target only"]
    #[should_panic(expected = "example")]
    fn expects_a_panic() {
        panic!("example");
    }
}
