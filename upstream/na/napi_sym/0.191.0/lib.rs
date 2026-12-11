#[macro_export]
macro_rules! napi_wrap {
    ($function:item) => {
        $function
    };
}

#[napi_sym::napi_sym]
pub fn napi_get_version() -> u32 {
    8
}
