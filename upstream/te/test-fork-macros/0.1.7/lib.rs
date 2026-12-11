#[cfg(test)]
#[test_fork::test]
#[should_panic(expected = "setup")]
fn expected_panic() {
    panic!("setup failed");
}

#[cfg(test)]
#[test_fork::fork]
#[test]
#[should_panic]
fn any_panic() {
    panic!("setup failed");
}

#[cfg(test)]
#[test_fork::test]
fn returns_result() -> Result<(), &'static str> {
    Ok(())
}
