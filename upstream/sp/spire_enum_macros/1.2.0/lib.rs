use spire_enum::prelude::{
    delegate_impl, delegated_enum, discriminant_generic_table, variant_generic_table,
    variant_type_table,
};

#[delegated_enum(extract_variants(derive(Debug)), impl_conversions)]
pub enum Payload {
    Text(String),
    Numeric { count: u32 },
}

#[delegated_enum]
pub enum Message {
    Plain(PlainMessage),
}

pub struct PlainMessage;

impl PlainMessage {
    pub fn count(&self) -> u32 {
        1
    }
}

#[delegate_impl]
impl Message {
    pub fn count(&self) -> u32;
}

#[variant_type_table(mod_name = count_table, ty_name = Counts)]
pub enum Count {
    Input(u32),
    Output(u64),
}

#[variant_generic_table(mod_name = value_table, ty_name = Values)]
pub enum Value {
    Number(u32),
    Text(String),
}

#[discriminant_generic_table(mod_name = level_table, ty_name = Levels)]
pub enum Level {
    Low,
    High,
}

pub fn low_value() -> u32 {
    Levels::new(3, 5)[Level::Low]
}
