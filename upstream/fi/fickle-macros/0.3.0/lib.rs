#[test]
#[fickle::fickle(retries = 2, passes = 2)]
fn checks() -> Result<(), ()> {
    Ok(())
}
