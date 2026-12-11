pub fn inline_program() -> &'static [u8] {
    tycho_asm_macros::tvmasm!("NOP")
}

pub fn file_program() -> &'static [u8] {
    tycho_asm_macros::include_tvmasm!("probe.tvm")
}
