use core::borrow::{Borrow, BorrowMut};
use openvm_circuit_primitives::{AlignedBorrow, ColumnsAir, StructReflection};
use openvm_circuit_primitives_derive::{AlignedBytesBorrow, BytesStateful, ColsRef};
use openvm_stark_backend::Stateful;

#[repr(C)]
#[derive(AlignedBorrow, StructReflection)]
pub struct Columns<T> {
    pub first: T,
    pub second: T,
}

#[derive(ColumnsAir)]
#[columns_via(Columns<u8>)]
pub struct Air;

#[repr(C)]
#[derive(AlignedBytesBorrow)]
pub struct Bytes(u32);

#[derive(BytesStateful)]
pub struct Wrapper<T>(T);

pub trait Layout {}

#[derive(ColsRef)]
#[config(Layout)]
pub struct Scalar<T> {
    pub first: T,
    pub second: T,
}

pub fn scalar_view<T, C: Layout>(values: &[T]) -> ScalarRef<'_, T> {
    ScalarRef::from::<C>(values)
}

pub fn width() -> usize {
    Columns::<u32>::width()
}

pub fn check_byte_borrows()
where
    [u8]: Borrow<Bytes> + BorrowMut<Bytes>,
{
}

pub fn store<T: Stateful<Vec<u8>>>(wrapper: &Wrapper<T>) -> Vec<u8> {
    wrapper.store_state()
}
