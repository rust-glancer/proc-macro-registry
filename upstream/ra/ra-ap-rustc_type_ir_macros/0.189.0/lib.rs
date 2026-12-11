use ra_ap_rustc_type_ir_macros::{
    GenericTypeVisitable, Lift_Generic, TypeFoldable_Generic, TypeVisitable_Generic,
};
use rustc_type_ir::Interner;
use std::marker::PhantomData;

#[derive(GenericTypeVisitable, TypeFoldable_Generic, TypeVisitable_Generic)]
pub struct Term<I: Interner> {
    ty: I::Ty,
}

#[derive(Lift_Generic)]
pub struct Marker<I: Interner> {
    marker: PhantomData<I>,
}
