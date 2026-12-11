#[cfg(test)]
use std::path::Path;

#[fstest::fstest(files = ["fixtures/message.txt"])]
fn verifies() {
    assert!(Path::new("message.txt").is_file());
}
