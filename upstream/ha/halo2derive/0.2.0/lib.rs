use midnight_curves::bn256::Fq;

pub const LIMBS: usize = Fq::NUM_LIMBS;
pub const BYTES: usize = Fq::SIZE;
pub const ZERO: Fq = Fq::zero();

pub fn round_trip(field: Fq) -> Option<Fq> {
    Fq::from_bytes(&field.square().to_bytes()).into()
}
