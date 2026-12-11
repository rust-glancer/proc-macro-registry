#[cfg(test)]
fn test_fixture(_: &std::path::Path, _: &str) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

datatest_mini::harness! {
    { test = test_fixture, root = "fixtures", pattern = r"\.txt$" },
}
