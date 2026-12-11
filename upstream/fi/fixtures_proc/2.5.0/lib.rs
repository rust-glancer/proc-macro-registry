#[cfg(test)]
mod tests {
    #[fixtures::fixtures(["samples/*.txt"])]
    #[fixtures::ignore(paths = "samples/slow.txt", reason = "slow sample")]
    #[test]
    fn check(path: &std::path::Path) {
        assert!(path.is_file());
    }
}
