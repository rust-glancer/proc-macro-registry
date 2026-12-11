pub fn text() -> String {
    rustcrypt_ct_macros::obf_lit!("sample")
}

pub fn bytes() -> Vec<u8> {
    rustcrypt_ct_macros::obf_lit_bytes!(b"sample")
}

pub fn c_string() -> Vec<u8> {
    rustcrypt_ct_macros::obf_lit_cstr!("sample")
}

pub fn arrays() -> ([u8; 3], [u8; 3]) {
    rustcrypt_ct_macros::obf_lit_array!(b"a\0z")
}
