use enum_variant_macros::{FromVariants, TryFromVariants};

#[derive(FromVariants, TryFromVariants)]
pub enum Value {
    Count(u8),
    Label(String),
}

impl From<Value> for &'static str {
    fn from(value: Value) -> Self {
        match value {
            Value::Count(_) => "Count",
            Value::Label(_) => "Label",
        }
    }
}
