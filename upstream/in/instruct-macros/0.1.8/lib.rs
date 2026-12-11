use instruct_macros::InstructMacro;
use instruct_macros_types::{ParameterInfo, StructInfo};

#[derive(InstructMacro)]
pub struct Reading {
    #[validate(custom = "positive")]
    amount: i32,
}

#[derive(InstructMacro)]
pub enum Kind {
    Short,
    Long,
}

fn positive(amount: &i32) -> Result<(), String> {
    if *amount > 0 {
        Ok(())
    } else {
        Err("must be positive".into())
    }
}

#[instruct_macros::validate]
pub fn value() -> u8 {
    3
}

pub fn sample() -> u8 {
    value()
}
