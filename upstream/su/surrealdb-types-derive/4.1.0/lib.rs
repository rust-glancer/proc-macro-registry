use surrealdb_types::{Kind, SqlFormat, SurrealDecode, SurrealValue, Value, kind, write_sql};

#[derive(SurrealValue)]
pub struct Counter {
    #[surreal(rename = "total")]
    pub value: i64,
}

#[derive(SurrealDecode)]
pub struct CounterRef<'a> {
    pub label: &'a str,
    pub value: i64,
}

pub fn label(value: &Value) -> Result<&str, surrealdb_types::Error> {
    CounterRef::decode_value(value).map(|counter| counter.label)
}

pub fn kind_of_counters() -> Kind {
    kind!(array<(Counter::kind_of())>)
}

pub fn formatted_counter(output: &mut String, counter: i64) {
    write_sql!(output, SqlFormat::SingleLine, "counter = {}", counter);
}
