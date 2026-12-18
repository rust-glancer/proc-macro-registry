#[abi_vtable_macro::abi_vtable(name = "calc")]
pub trait Calc {
    fn calculate(&self, value: u32) -> u32;
    fn reset(&self);
}

pub fn table_size() -> usize {
    core::mem::size_of::<CalcVtable>()
}
