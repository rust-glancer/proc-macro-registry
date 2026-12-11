use drop_struct_macro_derive::DropStructMacro;

unsafe fn free_c_str(value: *mut libc::c_char) {
    if !value.is_null() {
        drop(std::ffi::CString::from_raw(value));
    }
}

#[derive(DropStructMacro)]
pub struct ErrorData {
    pub text: *const libc::c_char,
}
