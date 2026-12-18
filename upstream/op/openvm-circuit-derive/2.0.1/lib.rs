use openvm_circuit::arch::AnyEnum;
use openvm_circuit_derive::AnyEnum as DeriveAnyEnum;

#[derive(DeriveAnyEnum)]
pub enum Inner {
    Number(u32),
}

#[derive(DeriveAnyEnum)]
pub enum Value {
    Name(String),
    #[any_enum]
    Nested(Inner),
}

pub fn number(value: &Value) -> Option<&u32> {
    value.as_any_kind().downcast_ref::<u32>()
}
