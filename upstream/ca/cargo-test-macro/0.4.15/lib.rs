#[cfg(test)]
#[cargo_test_support::cargo_test(>=1.85, reason = "edition support")]
fn edition() {
    let _ = std::env::current_dir();
}

#[cfg(test)]
#[cargo_test_support::cargo_test(ignore_windows = "platform-specific fixture")]
fn platform() {}
