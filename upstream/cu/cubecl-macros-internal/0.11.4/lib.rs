use cubecl_ir::prelude::*;
use cubecl_ir::{EnumSetType, NamedRewrite, TypeHash};

#[derive(Clone, Copy, PartialEq, Eq, EnumSetType)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(NamedRewrite)]
pub struct RemoveUnused<T>(T);

pub trait Pass {
    fn name(&self) -> &str;
}

pub struct RecordPass;

#[pass_name]
impl Pass for RecordPass {}

macro_rules! tag {
    ($name:ident) => {
        impl $name {
            pub const TAG: u32 = 1;
        }
    };
}

#[op_traits(tag)]
pub struct Tagged;

#[cube_op(name = "demo.value")]
pub struct DemoValue {
    pub value: Value,
}

pub fn make(ctx: &mut Context, value: Value) -> DemoValue {
    DemoValue::new(ctx, value)
}

#[derive(cubecl_macros_internal::TypeHash)]
pub struct TypeKey<T: TypeHash> {
    pub value: T,
    #[type_hash(as = u32)]
    pub reference: u64,
    #[type_hash(skip)]
    pub metadata: (),
}
