#[repr(C)]
#[derive(openvm_recursion_circuit_derive::AlignedBorrow)]
pub struct Row<T, const N: usize> {
    pub columns: [T; N],
}

pub fn columns(row: &mut Row<u32, 3>) -> &mut [u32] {
    row.as_slice_mut()
}
