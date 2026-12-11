#[cfg(test)]
mod tests {
    fn cases() -> Vec<datatest::DataTestCaseDesc<u32>> {
        vec![datatest::DataTestCaseDesc {
            case: 42,
            name: Some(String::from("answer")),
            location: String::from(file!()),
        }]
    }

    #[datatest::data(cases())]
    fn numbers(number: u32) {
        assert_eq!(number, 42);
    }

    fn exclude(path: &std::path::Path) -> bool {
        path.file_name().is_none()
    }

    #[datatest::files("fixtures", { input in r"^(.*)\.txt$" if !exclude, expected = "$1.out" })]
    fn compare_files(input: &str, expected: &str) {
        assert_eq!(input, expected);
    }

    #[datatest::test]
    #[should_panic(expected = "expected")]
    fn expected_error() {
        panic!("expected");
    }
}
