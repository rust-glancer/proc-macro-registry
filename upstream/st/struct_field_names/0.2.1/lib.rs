use struct_field_names::{EnumVariantNames, StructFieldNames};

#[derive(StructFieldNames)]
pub struct Record<'a, T: Copy> {
    pub name: &'a T,
    #[struct_field_names(skip)]
    pub ignored: u8,
}

#[derive(StructFieldNames)]
pub struct Tuple(pub u32);

#[derive(EnumVariantNames)]
pub enum Choice<T> {
    Text(T),
    First,
    #[enum_variant_names(skip)]
    Internal {
        value: T,
    },
}

pub fn names() -> (&'static str, &'static str, TupleFieldStaticStr) {
    (
        Record::<u8>::FIELD_NAMES.name,
        Choice::<u8>::VARIANT_NAMES.Text,
        Tuple::FIELD_NAMES,
    )
}
