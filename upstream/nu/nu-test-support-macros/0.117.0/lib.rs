use nu_protocol::ast::CellPath;
use nu_test_support::test_cell_path;

pub fn paths(column: &str, index: usize) -> [CellPath; 4] {
    [
        test_cell_path!(foo.bar),
        test_cell_path!(foo?.bar!),
        test_cell_path!(foo."bar baz".3),
        test_cell_path!((column).(index)),
    ]
}

#[cfg(test)]
mod tests {
    const VALUE: &str = "sample";

    #[nu_test_support::test]
    #[serial]
    #[env(REGISTRY_WITNESS = VALUE)]
    fn sample() -> nu_test_support::Result {
        let _ = super::paths("column", 1);
        Ok(())
    }
}
