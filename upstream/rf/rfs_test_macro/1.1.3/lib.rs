#[cfg(test)]
const CONFIG: &str = r#"---
- !directory
    name: witness
    content:
      - !file
          name: sample.txt
          content: !inline_text "fixture"
"#;

#[rfs_test_macro::rfs_test(config = CONFIG)]
fn read_fixture(dirname: &str) -> std::io::Result<()> {
    let path = std::path::Path::new(dirname).join("sample.txt");
    assert_eq!(std::fs::read_to_string(path)?, "fixture");
    Ok(())
}
