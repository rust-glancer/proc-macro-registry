#![allow(dead_code)]

use field_names::{FieldNames, VariantNames};

#[derive(FieldNames)]
struct Row<T> {
    name: T,
    #[field_names(skip)]
    internal: String,
    #[field_names(skip = false)]
    active: bool,
}

#[derive(VariantNames)]
enum Change {
    Begin,
    #[variant_names(skip = true)]
    Internal,
    End(u32),
}

pub const NAMES: [&str; 2] = Row::<String>::FIELDS;
pub const VARIANTS: [&str; 2] = Change::VARIANTS;
