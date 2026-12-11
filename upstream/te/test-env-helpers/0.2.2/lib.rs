#[cfg(test)]
mod tests {
    #[test_env_helpers::skip]
    #[test]
    fn skipped() {
        panic!("the real macro removes this test");
    }

    #[test_env_helpers::skip]
    mod disabled {
        #[test]
        fn nested() {
            panic!("the real macro removes the whole module");
        }
    }
}
