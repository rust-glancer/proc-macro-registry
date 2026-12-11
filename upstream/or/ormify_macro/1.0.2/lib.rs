use ormify::{Condition, FieldConditionBuilder, FieldType, Value, c};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, FieldType)]
#[ft(VarChar(14))]
pub enum Mood {
    #[default]
    Fine,
    Glad,
}

#[derive(Clone, Debug, Default, FieldType)]
#[ft(i16)]
pub enum Level {
    #[default]
    Low = 5,
    High = 9,
}

#[derive(Clone, Debug, Default, Deserialize, FieldType, Serialize)]
#[ft(Vec<u8>)]
pub struct Extra {
    enabled: bool,
}

pub struct QueryFields;

impl QueryFields {
    fn age(&self) -> FieldConditionBuilder<i32> {
        FieldConditionBuilder::new("age")
    }
}

pub fn conditions(fields: &QueryFields, limit: i32) -> [Condition; 3] {
    [
        c!(fields.age >= limit),
        c!(fields.age in [18..=65]),
        c!(fields.age in [21, 35]),
    ]
}

pub fn round_trip(value: Mood) -> ormify::Result<Mood> {
    let value: Value = value.to_value();
    Mood::try_from_value(value)
}
