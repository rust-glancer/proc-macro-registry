use wrapping_arithmetic::wrappit;

#[wrappit]
pub fn addition(left: u32, right: u32) -> u32 {
    left + right
}

#[wrappit]
pub fn subtract_one(mut value: u32) {
    value -= 1;
}
