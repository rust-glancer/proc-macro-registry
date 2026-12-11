use scsys::{Display, Get, GetMut, Getter, Set, With, Wrapper};
use serde::Serialize;

#[derive(Get, GetMut, Set, With)]
pub struct Config<T> {
    value: T,
}

#[derive(Getter, Display, Serialize)]
#[scsys(display(json))]
pub struct Record {
    name: String,
}

#[derive(Wrapper)]
pub struct Value<T>(T);

pub fn update(mut config: Config<String>, mut record: Record) -> (Value<usize>, String) {
    config.set_value(String::from("first"));
    config.value_mut().push_str(" value");
    record.name_mut().push_str(config.value());
    let config = config.with_value(String::from("other"));
    let wrapped = Value::new(config.value().clone()).map(|value| value.len());
    (wrapped, record.to_string())
}
