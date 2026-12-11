use smoke_macros::smoketest;

#[smoketest(value: smoke::generator::constant(1u32))]
fn positive(value: u32) -> bool {
    value > 0
}
