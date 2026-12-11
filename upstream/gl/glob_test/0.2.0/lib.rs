#[glob_test::glob("./fixtures/*.txt")]
fn check(path: &std::path::Path) {
    assert_eq!(path.extension().and_then(|ext| ext.to_str()), Some("txt"));
}
