#[etest::etest(skip = false, skip_result = Ok(()))]
fn checks() -> Result<(), &'static str> {
    if 2 + 2 == 4 {
        Ok(())
    } else {
        Err("arithmetic did not match")
    }
}
