use ff::{Field, PrimeField, PrimeFieldDecodingError};
use zeroize::Zeroize;

#[derive(PrimeField)]
#[PrimeFieldModulus = "17"]
#[PrimeFieldGenerator = "3"]
pub struct Fp(FpRepr);

pub fn representation() -> FpRepr {
    Fp::one().into_repr()
}
