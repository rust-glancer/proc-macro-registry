#[rt_local::runtime::core::test]
fn synchronous_core() -> Result<(), ()> {
    Ok(())
}

#[rt_local_macros::windows_test]
#[ignore]
fn synchronous_windows() {
    assert_eq!(1 + 1, 2);
}

#[rt_local::runtime::core::main]
pub async fn execute(input: u16) -> u16 {
    input
}

#[rt_local::runtime::core::test]
async fn async_core() {
    assert_eq!(execute(7), 7);
}
