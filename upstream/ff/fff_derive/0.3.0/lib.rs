use fff::PrimeField;

#[derive(PrimeField)]
#[PrimeFieldModulus = "52435875175126190479447740508185965837690552500527637822603658699938581184513"]
#[PrimeFieldGenerator = "7"]
pub struct Scalar(ScalarRepr);

pub fn encode(value: Scalar) -> ScalarRepr {
    value.into_repr()
}

pub fn sample_from_bytes(bytes: &[u8]) -> (u32, Option<Scalar>) {
    (Scalar::NUM_BITS, Scalar::from_random_bytes(bytes))
}
