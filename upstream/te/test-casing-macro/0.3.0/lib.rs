#[cfg(test)]
mod tests {
    use test_casing::{decorate, decorators::Timeout, test_casing};

    const CASES: [u32; 3] = [1, 2, 3];

    #[test_casing(3, CASES)]
    fn checks(value: u32) {
        assert!(value > 0);
    }

    #[test]
    #[decorate(Timeout::secs(1))]
    fn decorated() {}
}
