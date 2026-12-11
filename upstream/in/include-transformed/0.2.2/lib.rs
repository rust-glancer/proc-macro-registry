use include_transformed::include_nasm_bin;

pub const SAMPLE: &'static [u8; 3] = include_nasm_bin!("sample.asm");
