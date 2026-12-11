use abstract_bits::{AbstractBits, abstract_bits};

#[abstract_bits]
pub struct Width(pub u16);

pub fn width() -> usize {
    Width::MAX_BITS
}
