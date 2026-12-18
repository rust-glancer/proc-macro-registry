use n0_tracing_test::traced_test as capture;

#[capture]
#[test]
fn records_messages() {
    let message = "upload complete";
    tracing::info!("{}", message);
    let found = logs_contain(message);
    assert!(found);
    logs_assert(|lines| {
        if lines.iter().any(|line| line.contains(message)) {
            Ok(())
        } else {
            Err("missing upload event".to_owned())
        }
    });
}

#[n0_tracing_test::traced_test]
pub async fn recorded(needle: &str) -> bool {
    logs_contain(needle)
}

#[cfg(feature = "check-negative")]
fn unrelated() {
    let _ = logs_contain("outside"); // expected-error E0425
}
