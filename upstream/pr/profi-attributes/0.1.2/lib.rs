#[profi::profile]
pub fn measured(value: u32) -> u32 {
    value + 1
}

#[profi::main]
pub fn report() {
    let _ = measured(1);
}
