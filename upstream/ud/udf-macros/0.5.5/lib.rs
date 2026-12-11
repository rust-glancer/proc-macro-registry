use std::num::NonZeroU8;

use udf::{register, ArgList, BasicUdf, Init, Process, ProcessError, UdfCfg};

pub struct Count;

#[register(name = "count_items")]
impl BasicUdf for Count {
    type Returns<'a> = i64;

    fn init(_cfg: &UdfCfg<Init>, _args: &ArgList<Init>) -> Result<Self, String> {
        Ok(Self)
    }

    fn process<'a>(
        &'a mut self,
        _cfg: &UdfCfg<Process>,
        _args: &ArgList<Process>,
        _error: Option<NonZeroU8>,
    ) -> Result<Self::Returns<'a>, ProcessError> {
        Ok(42)
    }
}

pub fn entry() -> unsafe extern "C" fn(
    *mut udf::udf_sys::UDF_INIT,
    *mut udf::udf_sys::UDF_ARGS,
    *mut std::ffi::c_uchar,
    *mut std::ffi::c_uchar,
) -> std::ffi::c_longlong {
    count_items
}
