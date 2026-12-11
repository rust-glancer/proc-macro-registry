#[derive(objr_procmacro::ObjcInstance)]
#[repr(transparent)]
pub struct Widget(std::ffi::c_void);

pub fn greeting() -> &'static objr::foundation::NSString {
    objr_procmacro::objc_nsstring!("Hello")
}
