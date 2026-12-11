#[tagrs::tag("smoke")]
#[test]
fn checks_value() -> anyhow::Result<()> {
    assert_eq!(Some(5), [5].first().copied());
    Ok(())
}
