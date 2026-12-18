#[skuld::label]
pub const SMOKE: skuld::Label;

#[skuld::fixture(scope = process, labels = [SMOKE])]
fn sample() -> Result<u32, String> {
    Ok(7)
}

#[skuld::test(labels = [SMOKE])]
fn works() {
    let _ = sample;
}
