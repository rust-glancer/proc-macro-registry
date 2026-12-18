use starknet_ff::FieldElement;
use stwo_cairo_serialize::{CairoDeserialize, CairoSerialize};

#[derive(CairoSerialize, CairoDeserialize)]
pub struct Record<T>
where
    T: CairoSerialize + CairoDeserialize,
{
    id: u32,
    values: Vec<T>,
}

pub fn round_trip(record: &Record<u64>) -> Record<u64> {
    let mut output: Vec<FieldElement> = Vec::new();
    record.serialize(&mut output);
    Record::deserialize(&mut output.iter())
}
