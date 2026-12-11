//! A custom data type can be constructed, converted to model Data, and encoded as Arrow.

use nautilus_core::UnixNanos;

#[nautilus_serialization::arrow_custom_data]
#[nautilus_model::custom_data]
pub struct Sequence {
    pub value: u64,
    pub ts_event: UnixNanos,
    pub ts_init: UnixNanos,
}

#[test]
fn generated_constructor_and_arrow_traits_work_together() {
    use nautilus_model::data::{Data, HasTsInit};
    use nautilus_serialization::arrow::{
        ArrowSchemaProvider, DecodeDataFromRecordBatch, EncodeToRecordBatch,
    };

    let input = Sequence::new(42, UnixNanos::from(1u64), UnixNanos::from(2u64));
    assert_eq!(input.ts_init(), UnixNanos::from(2u64));
    assert_eq!(Sequence::get_schema(None).field(0).name(), "value");
    let metadata = input.metadata();
    let batch = Sequence::encode_batch(&metadata, &[input.clone()]).unwrap();
    assert_eq!(batch.num_rows(), 1);
    let decoded = Sequence::decode_data_batch(&metadata, batch).unwrap();
    let value = Sequence::try_from(decoded.into_iter().next().unwrap()).unwrap();
    assert_eq!(value, input);
    assert_eq!(Sequence::try_from(Data::from(input)).unwrap().value, 42);
}
