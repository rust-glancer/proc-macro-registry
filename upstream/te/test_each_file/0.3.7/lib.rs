#[cfg(test)]
mod tests {
    fn check_text([text]: [&str; 1]) {
        assert!(!text.is_empty());
    }

    fn check_path([path]: [&std::path::Path; 1]) {
        assert!(path.is_file());
    }

    test_each_file::test_each_file!(for ["txt"] in "fixtures" as text_cases => check_text);
    test_each_file::test_each_path!(for ["txt"] in "fixtures" as path_cases => check_path);
}
