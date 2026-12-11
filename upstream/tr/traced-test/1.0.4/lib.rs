use traced_test::traced_test;

#[traced_test(trace = true)]
fn check() -> Result<(), String> {
    Ok(())
}

#[traced_test]
async fn check_async() {
    assert!(std::future::ready(true).await);
}

#[traced_test]
#[should_fail(message = "expected failure")]
fn expected_failure() {
    panic!("expected failure");
}
