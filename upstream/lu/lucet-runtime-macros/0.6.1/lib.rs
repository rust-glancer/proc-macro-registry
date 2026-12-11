use lucet_runtime::vmctx::Vmctx;

#[lucet_runtime::lucet_hostcall]
pub fn answer(_vm: &mut Vmctx, value: u32) -> u32 {
    value + 1
}
