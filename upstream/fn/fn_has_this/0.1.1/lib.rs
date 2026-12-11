use core::ffi::c_void;
use fn_has_this::has_this;

#[has_this("*mut c_void")]
pub unsafe extern "C" fn read_pointer(data: i32) -> (*mut c_void, i32) {
    (this, data)
}

#[has_this("me: *mut c_void")]
pub type Callback = unsafe extern "C" fn(i32);
