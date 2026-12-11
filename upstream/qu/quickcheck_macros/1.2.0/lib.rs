use quickcheck_macros::quickcheck as check_property;

#[check_property]
#[ignore = "witness compilation only"]
fn swap_preserves_sum((x, y): (u32, u32)) -> bool {
    x.wrapping_add(y) == y.wrapping_add(x)
}

#[check_property]
static REVERSE_TWICE: fn(Vec<u32>) -> bool = |items| {
    let round_trip: Vec<_> = items.iter().copied().rev().rev().collect();
    items == round_trip
};

#[cfg(test)]
#[quickcheck_macros::quickcheck]
const fn counts_bits(value: u8) -> bool {
    value.count_ones() + value.count_zeros() == u8::BITS
}
