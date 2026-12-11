use devela_macros::{
    cif, coalesce, compile, compile_attr, field_of, ident_total, macro_apply, macro_derive,
    macro_derive_with, repeat,
};

macro_rules! keep_item {
    (($label:literal) $item:item) => {
        $item
    };
}
macro_rules! type_name {
    (($label:literal) pub struct $name:ident;) => {
        impl $name {
            pub const LABEL: &'static str = $label;
        }
    };
}

#[compile(true)]
#[compile_attr(true, derive(Debug))]
pub struct Pair(pub u32, pub u32);

#[macro_apply(keep_item("source"))]
pub struct Source;

#[macro_derive(Debug, type_name!("record"))]
pub struct Record;

#[macro_derive_with(type_name("target"))]
pub struct Target;

pub fn values(pair: Pair) -> (u32, usize, bool) {
    let mut counter = coalesce!(, field_of!(pair, 1), 0);
    repeat!(3, counter += 1);
    (counter, ident_total!(one, one, two), cif!(some(record)))
}

devela_macros::paste! {
    pub const [<ITEM _VALUE>]: u32 = 3;
}

pub fn pasted_value() -> u32 {
    devela_macros::paste! { [<ITEM _VALUE>] }
}
