#[cfg(test)]
mod tests {
    use simple_test_case::{dir_cases, test_case};

    fn fixture() -> usize {
        5
    }

    #[test_case(fixture(), 5; "one fixture")]
    #[test]
    fn checks(value: usize, expected: usize) {
        assert_eq!(value, expected);
    }

    #[dir_cases("fixtures")]
    #[test]
    fn checks_file(path: &str, contents: &str) {
        assert!(path.ends_with("sample.txt"));
        assert!(!contents.is_empty());
    }
}
