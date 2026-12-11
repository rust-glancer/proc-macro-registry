pub trait Count {
    fn count(&self, offset: u64) -> u64;
}

impl Count for u64 {
    fn count(&self, offset: u64) -> u64 {
        self + offset
    }
}

#[enum_delegate::implement(Count, trait Count { fn count(&self, offset: u64) -> u64; })]
pub enum Value {
    Integer(u64),
}

#[enum_delegate::implement_conversions]
pub enum Message {
    Text(String),
    Bytes(Vec<u8>),
}

#[enum_delegate::implement_for(Value, enum Value { Integer(u64) })]
pub trait Label {
    fn label(&self) -> &'static str;
}

impl Label for u64 {
    fn label(&self) -> &'static str {
        "integer"
    }
}

pub fn convert(value: u64) -> (u64, &'static str, Result<u64, ()>) {
    let value = Value::from(value);
    (value.count(1), value.label(), value.try_into())
}
