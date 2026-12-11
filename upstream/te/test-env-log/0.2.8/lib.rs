#[cfg(test)]
#[allow(deprecated)]
#[test_env_log::test(tokio::test)]
async fn wrapped_test() {
    std::future::ready(()).await;
}

#[cfg(test)]
#[allow(deprecated)]
#[test_env_log::test]
fn builtin_test() -> Result<(), String> {
    Ok(())
}
