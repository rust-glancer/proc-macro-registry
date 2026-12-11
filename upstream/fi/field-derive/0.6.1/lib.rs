pub use wagyu_zcash::librustzcash;

mod tiny {
    use field_derive::PrimeField;
    use wagyu_zcash::librustzcash::algebra::field::{
        Field, PrimeField, PrimeFieldDecodingError, PrimeFieldRepr,
    };

    #[derive(PrimeField)]
    #[PrimeFieldModulus = "17"]
    #[PrimeFieldGenerator = "3"]
    pub struct Tiny(TinyRepr);
}

pub use tiny::{Tiny, TinyRepr};

pub fn one() -> Tiny {
    use librustzcash::algebra::field::Field;
    Tiny::one()
}
