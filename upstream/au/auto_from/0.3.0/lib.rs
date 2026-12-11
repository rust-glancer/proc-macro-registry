use auto_from::From as AutoFrom;

#[derive(Debug, PartialEq, AutoFrom)]
pub enum Value {
    Number(u32),
    Text {
        label: String,
    },
    #[auto_from(skip)]
    Explicit(u32),
    Pair(u16, u16),
    Empty,
}

pub fn exercise() {
    assert_eq!(Value::from(42_u32), Value::Number(42));
    assert_eq!(
        Value::from(String::from("sample")),
        Value::Text {
            label: String::from("sample"),
        },
    );
}
