#[qcheck_macros::quickcheck]
fn addition_is_commutative(left: u16, right: u16) -> bool {
    left.wrapping_add(right) == right.wrapping_add(left)
}

#[qcheck_macros::quickcheck]
static XOR_IS_ITS_OWN_INVERSE: fn(u8, u8) -> bool = |left, right| ((left ^ right) ^ right) == left;
