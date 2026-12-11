#[cfg(test)]
mod tests {
    use sealed_test::prelude::*;

    fn setup() {}
    fn cleanup() {}

    #[sealed_test(files = ["fixtures/sample.txt"], env = [("MODE", "test")], before = setup(), after = cleanup())]
    fn inherits_fixture_and_environment() {
        assert!(std::path::Path::new("sample.txt").is_file());
        assert_eq!(std::env::var("MODE").unwrap(), "test");
    }
}
