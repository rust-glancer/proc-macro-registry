use enum_const_value::EnumConstValue;

#[derive(EnumConstValue)]
pub enum Unit {
    New,
    Ready,
}

#[derive(EnumConstValue)]
pub enum Data {
    Ready,
    Named { value: u32 },
    Text(String),
}

pub fn query(data: &Data) -> ([Unit; 2], &'static str, i32, i32) {
    (
        Unit::all_values(),
        data.retrieve_ident(),
        data.const_value(),
        DataConstValue::Text.const_value(),
    )
}
