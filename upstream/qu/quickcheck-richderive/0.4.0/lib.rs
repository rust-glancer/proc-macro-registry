#[derive(Clone, quickcheck_richderive::Arbitrary)]
pub struct Record {
    pub code: u16,
    #[quickcheck(default)]
    pub label: String,
}

#[quickcheck_richderive::quickcheck(cases = 200, gen_size = 12)]
fn commutative(left: u8, right: u8) -> bool {
    left.wrapping_add(right) == right.wrapping_add(left)
}
