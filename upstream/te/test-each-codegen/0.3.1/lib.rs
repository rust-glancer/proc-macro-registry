#[test_each::file(glob = "fixtures/*.txt", name(segments = 2, index))]
fn verify_file(text: &str) {
    assert!(text.contains("sample"));
}

#[test_each::blob(glob = "fixtures/*.txt", name(segments = 2, index))]
fn verify_blob(bytes: &[u8]) {
    assert!(bytes.starts_with(b"sample"));
}

#[test_each::path(glob = "fixtures/*.txt", name(segments = 2, index))]
fn verify_path(path: &std::path::Path) {
    assert!(path.is_file());
}
