use arrow2_convert_derive::{ArrowDeserialize, ArrowField, ArrowSerialize};

#[derive(ArrowField, ArrowSerialize, ArrowDeserialize)]
pub struct Row {
    pub label: String,
    #[arrow_field(skip)]
    pub hidden: bool,
    pub count: u32,
}

#[derive(ArrowField, ArrowSerialize, ArrowDeserialize)]
#[arrow_field(transparent)]
pub struct Identifier(pub u64);

#[derive(ArrowField, ArrowDeserialize)]
#[arrow_field(type = "sparse")]
pub enum Value {
    Number(u32),
    Empty,
}
