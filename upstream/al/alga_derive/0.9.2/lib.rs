use alga::general::{AbstractMagma, Additive, Identity, TwoSidedInverse};
use alga_derive::Alga;

#[derive(Alga, Clone, PartialEq, Eq)]
#[alga_traits(Group(Additive))]
pub struct Wrapped(u8);

impl AbstractMagma<Additive> for Wrapped {
    fn operate(&self, other: &Self) -> Self {
        Self(self.0.wrapping_add(other.0))
    }
}

impl Identity<Additive> for Wrapped {
    fn identity() -> Self {
        Self(0)
    }
}

impl TwoSidedInverse<Additive> for Wrapped {
    fn two_sided_inverse(&self) -> Self {
        Self(self.0.wrapping_neg())
    }
}
