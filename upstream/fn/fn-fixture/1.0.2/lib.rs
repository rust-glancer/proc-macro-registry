#[fn_fixture::snapshot("fixtures")]
fn number(value: &str) -> u32 {
    value.trim().parse().unwrap()
}
