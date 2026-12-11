use ff::PrimeField;
use ff_derive_num::Num;

#[derive(PrimeField, Num)]
#[PrimeFieldModulus = "70386805592835581672624750593"]
#[PrimeFieldGenerator = "17"]
#[PrimeFieldReprEndianness = "little"]
pub struct Field([u64; 2]);

pub fn field_element(input: &str) -> Result<Field, std::num::ParseIntError> {
    num_traits::Num::from_str_radix(input, 10)
}
