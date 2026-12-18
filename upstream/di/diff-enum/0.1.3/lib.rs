use diff_enum::common_fields;

#[common_fields {
    name: String,
    size: u32,
}]
#[derive(Debug)]
pub enum Value {
    Detailed { active: bool },
    Empty,
}

pub fn summary(value: &Value) -> (&str, u32) {
    (value.name(), *value.size())
}

pub fn new_empty() -> Value {
    Value::Empty {
        name: String::new(),
        size: 0,
    }
}
