#![allow(dead_code)]

use enumset::{EnumSet, EnumSetType, EnumSetTypeWithRepr};

#[derive(EnumSetType)]
enum Flag {
    Read,
    Write,
}

#[derive(EnumSetType)]
#[enumset(repr = "u16", no_ops)]
enum Wide {
    High = 11,
}

#[derive(Clone, Copy, Eq, PartialEq, EnumSetType)]
#[enumset(repr = "array", no_super_impls = true)]
enum Array {
    High = 250,
}

fn check() {
    let _: EnumSet<Flag> = Flag::Read | Flag::Write;
    let _: <Wide as EnumSetTypeWithRepr>::Repr = EnumSet::only(Wide::High).as_repr();
    let _: EnumSet<Array> = !Array::High;
}
