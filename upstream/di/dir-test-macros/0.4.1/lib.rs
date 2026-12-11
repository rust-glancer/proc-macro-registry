#[cfg(test)]
mod tests {
    use dir_test::{dir_test, Fixture};

    fn load(path: &str) -> String {
        std::fs::read_to_string(path).expect("the fixture is readable")
    }

    #[dir_test(
        dir: "$CARGO_MANIFEST_DIR/fixtures",
        glob: "*.txt",
        loader: load,
        postfix: "snapshot",
    )]
    fn fixture_test(fixture: Fixture<String>) {
        assert_eq!(fixture.content().trim(), "sample");
    }
}
