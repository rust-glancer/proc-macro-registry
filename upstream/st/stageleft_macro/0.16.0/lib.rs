//! A quoted expression is type-checked in the caller, and exported generated items stay visible.

#![allow(unexpected_cfgs)]

macro_rules! make_types {
    () => {
        pub struct Record;
        pub struct Index;
    };
}

#[stageleft::export(Record, Index)]
make_types!();

pub fn quoted_number() -> impl stageleft::Quoted<'static, u32> {
    stageleft::q!(12u32 + 30)
}

#[test]
fn export_keeps_both_types() {
    let _: Record = Record;
    let _: Index = Index;
}
